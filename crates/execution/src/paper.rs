use crate::broker::{Broker, BrokerError};
use crate::config::ExecutionConfig;
use crate::simulator::ExecutionSimulator;
use async_trait::async_trait;
use chrono::Utc;
use sqlx::PgPool;
use std::collections::HashMap;
use tracing::info;
use trading_core::{Candle, MarketConfig, Order, OrderStatus, Symbol, Trade};
use uuid::Uuid;

pub struct PaperBroker {
    pool: Option<PgPool>,
    simulator: ExecutionSimulator,
    // Keep orders for status queries
    orders: HashMap<Uuid, Order>,
    // Track prior candles per symbol for volatility calculation (NO LOOK-AHEAD)
    prior_candles: HashMap<Symbol, Vec<Candle>>,
    // Track previous close per symbol for gap detection and limits
    prev_closes: HashMap<Symbol, rust_decimal::Decimal>,
    // Track last candle per symbol for symbol extraction
    last_candles: HashMap<Symbol, Candle>,
}

impl PaperBroker {
    pub fn new(
        pool: Option<PgPool>,
        exec_config: ExecutionConfig,
        market_config: MarketConfig,
    ) -> Self {
        let simulator = ExecutionSimulator::new(exec_config, market_config.clone());
        Self {
            pool,
            simulator,
            orders: HashMap::new(),
            prior_candles: HashMap::new(),
            prev_closes: HashMap::new(),
            last_candles: HashMap::new(),
        }
    }

    pub fn with_default_config(pool: Option<PgPool>, market_config: MarketConfig) -> Self {
        Self::new(pool, ExecutionConfig::default(), market_config)
    }

    async fn save_order(&self, order: &Order) -> Result<(), BrokerError> {
        if let Some(pool) = &self.pool {
            sqlx::query(
                r#"
                INSERT INTO orders (id, symbol, market, side, order_type, quantity, price, status, created_at, updated_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                ON CONFLICT (id) DO UPDATE
                SET status = EXCLUDED.status, updated_at = EXCLUDED.updated_at
                "#,
            )
            .bind(order.id)
            .bind(&order.symbol.ticker)
            .bind(order.symbol.market.as_str())
            .bind(serde_json::to_string(&order.side).unwrap())
            .bind(serde_json::to_string(&order.order_type).unwrap())
            .bind(order.quantity)
            .bind(order.price)
            .bind(serde_json::to_string(&order.status).unwrap())
            .bind(order.created_at)
            .bind(order.updated_at)
            .execute(pool)
            .await
            .map_err(|e| BrokerError::Other(e.to_string()))?;
        }
        Ok(())
    }

    async fn save_trade(&self, trade: &Trade) -> Result<(), BrokerError> {
        if let Some(pool) = &self.pool {
            sqlx::query(
                r#"
                INSERT INTO trades (id, order_id, symbol, market, side, quantity, price, commission, timestamp)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                "#,
            )
            .bind(trade.id)
            .bind(trade.order_id)
            .bind(&trade.symbol.ticker)
            .bind(trade.symbol.market.as_str())
            .bind(serde_json::to_string(&trade.side).unwrap())
            .bind(trade.quantity)
            .bind(trade.price)
            .bind(trade.commission)
            .bind(trade.timestamp)
            .execute(pool)
            .await
            .map_err(|e| BrokerError::Other(e.to_string()))?;
        }
        Ok(())
    }

    /// Process market data with symbol context
    pub async fn process_market_data_with_symbol(
        &mut self,
        symbol: &Symbol,
        candle: &Candle,
    ) -> Result<Vec<Trade>, BrokerError> {
        // Update prior candles (maintain rolling window, NO LOOK-AHEAD)
        let symbol_candles = self
            .prior_candles
            .entry(symbol.clone())
            .or_insert_with(Vec::new);

        // Keep only last 20 candles for volatility calculation
        symbol_candles.push(candle.clone());
        if symbol_candles.len() > 20 {
            symbol_candles.remove(0);
        }

        // Get previous close for gap detection and limit calculations
        let prev_close = self.prev_closes.get(symbol).copied();

        // Update previous close
        self.prev_closes.insert(symbol.clone(), candle.close);
        self.last_candles.insert(symbol.clone(), candle.clone());

        // Get prior candles for this symbol (ONLY past data)
        let prior_candles = symbol_candles
            .iter()
            .filter(|c| c.timestamp < candle.timestamp)
            .cloned()
            .collect::<Vec<_>>();

        // Filter orders for this symbol
        let symbol_orders: Vec<Order> = self
            .simulator
            .open_orders()
            .values()
            .filter(|o| &o.symbol == symbol)
            .cloned()
            .collect();

        if symbol_orders.is_empty() {
            return Ok(Vec::new());
        }

        // Create temporary simulator for this symbol's orders
        let mut temp_simulator = ExecutionSimulator::new(
            self.simulator.config().clone(),
            self.simulator.market_config().clone(),
        );
        for order in &symbol_orders {
            temp_simulator.add_order(order.clone());
        }

        // Process candle through simulator
        let trades = temp_simulator.process_candle(candle, &prior_candles, prev_close)?;

        // Update main simulator with results
        for (id, updated_order) in temp_simulator.open_orders() {
            // Re-add to simulator (will replace existing)
            self.simulator.add_order(updated_order.clone());
            // Also update our orders map
            if let Some(order) = self.orders.get_mut(id) {
                *order = updated_order.clone();
            }
        }

        // Save trades and updated orders
        for trade in &trades {
            self.save_trade(trade).await?;
        }
        for order in self.orders.values() {
            if order.status == OrderStatus::Filled || order.status == OrderStatus::PartiallyFilled {
                self.save_order(order).await?;
            }
        }

        Ok(trades)
    }
}

#[async_trait]
impl Broker for PaperBroker {
    async fn submit_order(&mut self, mut order: Order) -> Result<Order, BrokerError> {
        // Check if session is open (if configured to queue)
        let market_config = self.simulator.market_config();
        if !market_config.is_session_open(order.created_at) {
            if !self.simulator.config().queue_out_of_session_orders {
                return Err(BrokerError::MarketClosed);
            }
            // Queue the order - it will be processed when session opens
        }

        order.status = OrderStatus::Submitted;
        order.updated_at = Utc::now();
        self.orders.insert(order.id, order.clone());
        self.simulator.add_order(order.clone());
        self.save_order(&order).await?;
        info!("Submitted order: {:?}", order.id);
        Ok(order)
    }

    async fn cancel_order(&mut self, order_id: Uuid) -> Result<(), BrokerError> {
        if let Some(order) = self.orders.get_mut(&order_id) {
            if order.status == OrderStatus::Filled {
                return Err(BrokerError::Other("Cannot cancel filled order".to_string()));
            }
            order.status = OrderStatus::Cancelled;
            order.updated_at = Utc::now();
            let order_clone = order.clone();
            self.simulator.remove_order(&order_id);
            self.save_order(&order_clone).await?;
            info!("Cancelled order: {:?}", order_id);
            Ok(())
        } else {
            Err(BrokerError::OrderNotFound(order_id))
        }
    }

    async fn get_order_status(&self, order_id: Uuid) -> Result<Order, BrokerError> {
        self.orders
            .get(&order_id)
            .cloned()
            .ok_or(BrokerError::OrderNotFound(order_id))
    }

    async fn process_market_data(&mut self, candle: &Candle) -> Result<Vec<Trade>, BrokerError> {
        // Since Broker trait doesn't provide symbol, we need to infer from orders
        // Find which symbol this candle belongs to by checking open orders
        let symbols_with_orders: Vec<Symbol> = self
            .simulator
            .open_orders()
            .values()
            .map(|o| o.symbol.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        // If we have a last candle for a symbol, use that to match
        // Otherwise, try to match by timestamp proximity
        let mut matched_symbol = None;
        for symbol in &symbols_with_orders {
            if let Some(last_candle) = self.last_candles.get(symbol) {
                // Simple heuristic: if timestamps are close, assume same symbol
                let time_diff = (candle.timestamp - last_candle.timestamp)
                    .num_seconds()
                    .abs();
                if time_diff < 86400 {
                    // Within 24 hours
                    matched_symbol = Some(symbol.clone());
                    break;
                }
            }
        }

        // If no match found, use first symbol with orders (fallback)
        let symbol = matched_symbol.unwrap_or_else(|| {
            symbols_with_orders.first().cloned().unwrap_or_else(|| {
                // Create a dummy symbol - this is a limitation of the current Broker trait
                // In production, candles should include symbol or we need a different API
                trading_core::Symbol::new(self.simulator.market_config().market, "UNKNOWN")
            })
        });

        self.process_market_data_with_symbol(&symbol, candle).await
    }
}
