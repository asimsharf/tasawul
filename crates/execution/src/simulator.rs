use crate::broker::BrokerError;
use crate::config::ExecutionConfig;
use chrono::Utc;
use rust_decimal::Decimal;
use rust_decimal::MathematicalOps;
use rust_decimal_macros::dec;
use std::collections::HashMap;
use tracing::{debug, warn};
use trading_core::{Candle, Market, MarketConfig, Order, OrderSide, OrderStatus, OrderType, Trade};

/// Execution context for fill simulation
#[derive(Debug, Clone)]
pub struct ExecutionContext {
    /// Current candle
    pub candle: Candle,
    /// Previous candles for volatility/volume calculation (ONLY past data)
    pub prior_candles: Vec<Candle>,
    /// Previous close for gap detection and limit calculations
    pub prev_close: Option<Decimal>,
    /// Market configuration
    pub market_config: MarketConfig,
    /// Execution configuration
    pub exec_config: ExecutionConfig,
}

/// Result of fill simulation
#[derive(Debug, Clone)]
pub struct FillResult {
    /// Filled quantity (may be partial)
    pub filled_quantity: Decimal,
    /// Fill price
    pub fill_price: Decimal,
    /// Commission
    pub commission: Decimal,
    /// Whether the fill was complete
    pub is_complete: bool,
    /// Reason if fill was rejected/partial
    pub reason: Option<String>,
}

pub struct ExecutionSimulator {
    config: ExecutionConfig,
    market_config: MarketConfig,
    open_orders: HashMap<uuid::Uuid, Order>,
}

impl ExecutionSimulator {
    pub fn new(config: ExecutionConfig, market_config: MarketConfig) -> Self {
        Self {
            config,
            market_config,
            open_orders: HashMap::new(),
        }
    }

    /// Add an order to the order book
    pub fn add_order(&mut self, order: Order) {
        self.open_orders.insert(order.id, order);
    }

    /// Remove an order from the order book
    pub fn remove_order(&mut self, order_id: &uuid::Uuid) -> Option<Order> {
        self.open_orders.remove(order_id)
    }

    /// Get all open orders
    pub fn open_orders(&self) -> &HashMap<uuid::Uuid, Order> {
        &self.open_orders
    }

    /// Process a candle and generate fills
    pub fn process_candle(
        &mut self,
        candle: &Candle,
        prior_candles: &[Candle],
        prev_close: Option<Decimal>,
    ) -> Result<Vec<Trade>, BrokerError> {
        // Check if session is open
        if !self.market_config.is_session_open(candle.timestamp) {
            debug!("Session closed at {}", candle.timestamp);
            return Ok(Vec::new());
        }

        let mut trades = Vec::new();

        // Calculate daily price limits for Tadawul
        let (limit_up, limit_down) = self.calculate_daily_limits(candle, prev_close);

        // Prepare execution context (clone configs to avoid borrow issues)
        let ctx = ExecutionContext {
            candle: candle.clone(),
            prior_candles: prior_candles.to_vec(),
            prev_close,
            market_config: self.market_config.clone(),
            exec_config: self.config.clone(),
        };

        // Collect order IDs to process (to avoid borrow conflicts)
        let order_ids: Vec<_> = self.open_orders.keys().cloned().collect();

        for order_id in order_ids {
            let order = self.open_orders.get_mut(&order_id).unwrap();
            if order.is_filled() {
                continue;
            }

            // Check if order should be filled based on order type
            let should_attempt_fill = match order.order_type {
                OrderType::Market => true,
                OrderType::Limit => {
                    if let Some(limit_price) = order.price {
                        match order.side {
                            OrderSide::Buy => candle.low <= limit_price,
                            OrderSide::Sell => candle.high >= limit_price,
                        }
                    } else {
                        false
                    }
                }
                OrderType::Stop => {
                    if let Some(stop_price) = order.stop_price {
                        match order.side {
                            OrderSide::Buy => candle.high >= stop_price,
                            OrderSide::Sell => candle.low <= stop_price,
                        }
                    } else {
                        false
                    }
                }
                OrderType::StopLimit => {
                    if let (Some(stop_price), Some(limit_price)) = (order.stop_price, order.price) {
                        let stop_triggered = match order.side {
                            OrderSide::Buy => candle.high >= stop_price,
                            OrderSide::Sell => candle.low <= stop_price,
                        };
                        stop_triggered
                            && match order.side {
                                OrderSide::Buy => candle.low <= limit_price,
                                OrderSide::Sell => candle.high >= limit_price,
                            }
                    } else {
                        false
                    }
                }
            };

            if !should_attempt_fill {
                continue;
            }

            // Check Tadawul daily limits
            if let Some(limit_up_price) = limit_up {
                if candle.high >= limit_up_price {
                    // Limit up hit
                    if order.side == OrderSide::Buy && !self.config.tadawul_limit_up_allow_buys {
                        debug!("Order {} blocked: limit up hit, buys not allowed", order.id);
                        continue;
                    }
                }
            }

            if let Some(limit_down_price) = limit_down {
                if candle.low <= limit_down_price {
                    // Limit down hit
                    if order.side == OrderSide::Sell && !self.config.tadawul_limit_down_allow_sells
                    {
                        debug!(
                            "Order {} blocked: limit down hit, sells not allowed",
                            order.id
                        );
                        continue;
                    }
                }
            }

            // Clone order for fill simulation (to avoid borrow issues)
            // Use scope block to end mutable borrow before calling simulate_fill
            let order_for_fill = {
                let order_ref = self.open_orders.get(&order_id).unwrap();
                order_ref.clone()
            };

            // Simulate fill with liquidity awareness (mutable borrow has ended)
            match self.simulate_fill(&order_for_fill, &ctx) {
                Ok(fill_result) => {
                    if fill_result.filled_quantity > dec!(0) {
                        let trade = Trade::new(
                            order_for_fill.id,
                            order_for_fill.symbol.clone(),
                            order_for_fill.side,
                            fill_result.filled_quantity,
                            fill_result.fill_price,
                            fill_result.commission,
                        );

                        // Update order (re-borrow after simulate_fill call)
                        let updated_order = self.open_orders.get_mut(&order_id).unwrap();
                        updated_order.filled_quantity += fill_result.filled_quantity;
                        if fill_result.is_complete {
                            updated_order.status = OrderStatus::Filled;
                        } else {
                            updated_order.status = OrderStatus::PartiallyFilled;
                        }
                        updated_order.average_fill_price = Some(fill_result.fill_price);
                        updated_order.updated_at = Utc::now();

                        trades.push(trade);
                    }
                }
                Err(e) => {
                    warn!("Fill simulation failed for order {}: {}", order_id, e);
                }
            }
        }

        Ok(trades)
    }

    /// Calculate daily price limits for Tadawul
    fn calculate_daily_limits(
        &self,
        _candle: &Candle,
        prev_close: Option<Decimal>,
    ) -> (Option<Decimal>, Option<Decimal>) {
        if self.market_config.market != Market::TADAWUL {
            return (None, None);
        }

        if let Some(limit_pct) = self.config.tadawul_daily_limit_percent {
            if let Some(close) = prev_close {
                let limit_amount = close * limit_pct / dec!(100);
                let limit_up = close + limit_amount;
                let limit_down = close - limit_amount;
                return (Some(limit_up), Some(limit_down));
            }
        }

        (None, None)
    }

    /// Simulate a fill with liquidity awareness
    fn simulate_fill(
        &self,
        order: &Order,
        ctx: &ExecutionContext,
    ) -> Result<FillResult, BrokerError> {
        let remaining_qty = order.remaining_quantity();
        if remaining_qty <= dec!(0) {
            return Err(BrokerError::Other("Order already filled".to_string()));
        }

        // Calculate volatility from prior candles (NO LOOK-AHEAD)
        let volatility = self.calculate_volatility(&ctx.prior_candles);

        // Calculate dynamic slippage
        let slippage = self.calculate_dynamic_slippage(volatility, &ctx.exec_config);

        // Calculate spread
        let spread = ctx.exec_config.spread_bps_decimal();

        // Determine base fill price
        let base_price = match order.order_type {
            OrderType::Market => {
                // Use mid price for market orders
                (ctx.candle.high + ctx.candle.low) / dec!(2)
            }
            OrderType::Limit | OrderType::StopLimit => {
                // Use limit price if available
                order
                    .price
                    .unwrap_or((ctx.candle.high + ctx.candle.low) / dec!(2))
            }
            OrderType::Stop => {
                // Use stop price
                order
                    .stop_price
                    .unwrap_or((ctx.candle.high + ctx.candle.low) / dec!(2))
            }
        };

        // Apply spread and slippage
        let fill_price = match order.side {
            OrderSide::Buy => base_price * (dec!(1) + spread / dec!(2) + slippage),
            OrderSide::Sell => base_price * (dec!(1) - spread / dec!(2) - slippage),
        };

        // Volume participation model
        let max_fillable_qty =
            self.calculate_max_fillable_quantity(remaining_qty, &ctx.candle, &ctx.exec_config);

        let filled_quantity = if self.config.allow_partial_fills {
            max_fillable_qty.min(remaining_qty)
        } else {
            if max_fillable_qty >= remaining_qty {
                remaining_qty
            } else {
                // Cannot fill completely, reject or partial based on config
                return Err(BrokerError::Other(format!(
                    "Insufficient liquidity: need {}, available {}",
                    remaining_qty, max_fillable_qty
                )));
            }
        };

        let commission = self.calculate_commission(filled_quantity, fill_price, &ctx.exec_config);
        let is_complete = filled_quantity >= remaining_qty;

        Ok(FillResult {
            filled_quantity,
            fill_price,
            commission,
            is_complete,
            reason: if is_complete {
                None
            } else {
                Some(format!(
                    "Partial fill: {} of {}",
                    filled_quantity, remaining_qty
                ))
            },
        })
    }

    /// Calculate volatility from prior candles (rolling returns, NO LOOK-AHEAD)
    fn calculate_volatility(&self, prior_candles: &[Candle]) -> Decimal {
        if prior_candles.len() < 2 {
            return dec!(0.02); // Default 2% volatility
        }

        let returns: Vec<Decimal> = prior_candles
            .windows(2)
            .map(|w| {
                if w[0].close > dec!(0) {
                    (w[1].close - w[0].close) / w[0].close
                } else {
                    dec!(0)
                }
            })
            .collect();

        if returns.is_empty() {
            return dec!(0.02);
        }

        let mean: Decimal = returns.iter().sum::<Decimal>() / Decimal::from(returns.len());
        let variance: Decimal = returns
            .iter()
            .map(|r| (*r - mean) * (*r - mean))
            .sum::<Decimal>()
            / Decimal::from(returns.len());

        variance.sqrt().unwrap_or(dec!(0.02))
    }

    /// Calculate dynamic slippage based on volatility
    fn calculate_dynamic_slippage(&self, volatility: Decimal, config: &ExecutionConfig) -> Decimal {
        let base_slippage = config.slippage_bps_base_decimal();
        let vol_adjustment = volatility * config.slippage_vol_multiplier;
        base_slippage + vol_adjustment
    }

    /// Calculate maximum fillable quantity based on volume participation
    fn calculate_max_fillable_quantity(
        &self,
        order_qty: Decimal,
        candle: &Candle,
        config: &ExecutionConfig,
    ) -> Decimal {
        let max_volume_participation = candle.volume * config.max_participation_rate;
        order_qty.min(max_volume_participation).max(dec!(0))
    }

    /// Calculate commission
    fn calculate_commission(
        &self,
        quantity: Decimal,
        _price: Decimal,
        config: &ExecutionConfig,
    ) -> Decimal {
        let commission = quantity * config.commission_per_share;
        commission.max(config.min_commission)
    }

    /// Cancel orders at session close if configured
    pub fn cancel_at_session_close(&mut self) -> Vec<uuid::Uuid> {
        if !self.config.cancel_at_session_close {
            return Vec::new();
        }

        let mut cancelled = Vec::new();
        for (id, order) in self.open_orders.iter_mut() {
            if !order.is_filled() && order.status != trading_core::OrderStatus::Cancelled {
                order.status = trading_core::OrderStatus::Cancelled;
                order.updated_at = Utc::now();
                cancelled.push(*id);
            }
        }
        cancelled
    }

    /// Get market config
    pub fn market_config(&self) -> &MarketConfig {
        &self.market_config
    }

    /// Get execution config
    pub fn config(&self) -> &ExecutionConfig {
        &self.config
    }
}
