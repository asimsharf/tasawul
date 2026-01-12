use anyhow::Result;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::collections::HashMap;
use tracing::{info, warn};
use trading_core::{
    Candle, Market, Order, OrderSide, OrderType, Portfolio, RiskRules, Symbol, Timeframe, ATR,
};
use trading_data::{Calendar, DataProvider};
use trading_execution::{Broker, FillModel};
use trading_risk::RiskManager;
use trading_strategies::Strategy;

pub struct BacktestConfig {
    pub market: Market,
    pub symbols: Vec<Symbol>,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub timeframe: Timeframe,
    pub initial_capital: Decimal,
    pub risk_rules: RiskRules,
    pub fill_model: FillModel,
}

pub struct BacktestEngine {
    config: BacktestConfig,
    portfolio: Portfolio,
    risk_manager: RiskManager,
    calendar: Calendar,
    broker: Box<dyn Broker>,
    strategy: Box<dyn Strategy>,
    candles: HashMap<Symbol, Vec<Candle>>,
    equity_curve: Vec<(DateTime<Utc>, Decimal)>,
    trades: Vec<trading_core::Trade>,
    take_profit_prices: HashMap<Symbol, Decimal>,
    atr_calculators: HashMap<Symbol, ATR>,
    halted: bool,
    halt_reason: Option<String>,
}

impl BacktestEngine {
    pub fn new(
        config: BacktestConfig,
        calendar: Calendar,
        broker: Box<dyn Broker>,
        strategy: Box<dyn Strategy>,
    ) -> Self {
        let portfolio = Portfolio::new(config.initial_capital);
        let risk_manager = RiskManager::new(config.risk_rules.clone(), config.initial_capital);

        Self {
            config,
            portfolio,
            risk_manager,
            calendar,
            broker,
            strategy,
            candles: HashMap::new(),
            equity_curve: vec![],
            trades: Vec::new(),
            take_profit_prices: HashMap::new(),
            atr_calculators: HashMap::new(),
            halted: false,
            halt_reason: None,
        }
    }

    pub async fn run<P: DataProvider + ?Sized>(&mut self, provider: &P) -> Result<BacktestResult> {
        info!(
            "Starting backtest from {} to {}",
            self.config.start_date, self.config.end_date
        );

        // Load historical data (NO LOOK-AHEAD: load all data upfront but process chronologically)
        for symbol in &self.config.symbols {
            let data = provider
                .fetch_ohlcv(
                    symbol,
                    self.config.start_date,
                    self.config.end_date,
                    self.config.timeframe,
                )
                .await?;

            // Sort by timestamp to ensure chronological order
            let mut sorted_data = data;
            sorted_data.sort_by_key(|c| c.timestamp);
            self.candles.insert(symbol.clone(), sorted_data);
        }

        // Get all unique timestamps across all symbols, sorted
        let mut timestamps: Vec<DateTime<Utc>> = self
            .candles
            .values()
            .flat_map(|cs| cs.iter().map(|c| c.timestamp))
            .collect();
        timestamps.sort();
        timestamps.dedup();

        info!("Processing {} time steps", timestamps.len());

        // Event-driven loop: process each timestamp
        for timestamp in timestamps {
            if self.halted {
                break;
            }

            // Skip non-trading days (calendar check)
            let date = timestamp.date_naive();
            if !self.calendar.is_trading_day(date) {
                continue;
            }

            // Update portfolio with current prices and update ATR
            let mut prices = HashMap::new();
            for (symbol, candle_list) in &self.candles {
                if let Some(candle) = candle_list.iter().find(|c| c.timestamp == timestamp) {
                    prices.insert(symbol.clone(), candle.close);

                    // Update ATR calculator (only uses prior candles - no look-ahead)
                    let atr_calc = self
                        .atr_calculators
                        .entry(symbol.clone())
                        .or_insert_with(ATR::new);
                    atr_calc.update(candle);
                }
            }
            self.portfolio.update_equity(&prices);

            // Check risk guard
            let guard_result = self.risk_manager.check_guard(&self.portfolio, timestamp);
            if let trading_risk::guard::GuardResult::Halted(reason) = guard_result {
                self.halted = true;
                self.halt_reason = Some(reason);
                warn!("Backtest halted: {}", self.halt_reason.as_ref().unwrap());
                break;
            }

            // Check take profit exits BEFORE processing new fills
            self.check_take_profit_exits(timestamp, &prices).await?;

            // Process market data for broker (fills orders)
            // Collect candles first to avoid borrow conflicts
            let candles_for_timestamp: Vec<&Candle> = self
                .candles
                .values()
                .flat_map(|candle_list| candle_list.iter().find(|c| c.timestamp == timestamp))
                .collect();

            let mut fills_to_process = Vec::new();
            for candle in candles_for_timestamp {
                let fills = self.broker.process_market_data(candle).await?;
                fills_to_process.extend(fills);
            }

            for trade in fills_to_process {
                self.execute_trade(&trade)?;
                self.trades.push(trade);
            }

            // Generate strategy signals (using ONLY data up to current timestamp - no look-ahead)
            let strategy_ctx = self.build_strategy_context(timestamp);
            let signals = self.strategy.generate_signals(&strategy_ctx).await;

            // Execute signals
            for signal in signals {
                if self.halted {
                    break;
                }

                if signal.side == trading_strategies::strategy::SignalSide::Hold {
                    continue;
                }

                self.process_signal(&signal, timestamp, &prices).await?;
            }

            // Record equity curve
            self.equity_curve.push((timestamp, self.portfolio.equity));
        }

        // Final portfolio update
        let mut final_prices = HashMap::new();
        for (symbol, candle_list) in &self.candles {
            if let Some(last_candle) = candle_list.last() {
                final_prices.insert(symbol.clone(), last_candle.close);
            }
        }
        self.portfolio.update_equity(&final_prices);

        info!(
            "Backtest completed. Final equity: {}",
            self.portfolio.equity
        );

        Ok(BacktestResult {
            initial_capital: self.config.initial_capital,
            final_equity: self.portfolio.equity,
            equity_curve: self.equity_curve.clone(),
            trades: self.trades.clone(),
            portfolio: self.portfolio.clone(),
            halted: self.halted,
            halt_reason: self.halt_reason.clone(),
        })
    }

    fn build_strategy_context(
        &self,
        current_time: DateTime<Utc>,
    ) -> trading_strategies::strategy::StrategyContext {
        // CRITICAL: Only include candles up to current_time (no look-ahead)
        let mut historical_candles = HashMap::new();
        for (symbol, all_candles) in &self.candles {
            let filtered: Vec<Candle> = all_candles
                .iter()
                .filter(|c| c.timestamp <= current_time)
                .cloned()
                .collect();
            if !filtered.is_empty() {
                historical_candles.insert(symbol.clone(), filtered);
            }
        }

        let mut positions = HashMap::new();
        for (symbol, pos) in &self.portfolio.positions {
            positions.insert(symbol.clone(), pos.quantity);
        }

        trading_strategies::strategy::StrategyContext {
            current_time,
            candles: historical_candles,
            portfolio_value: self.portfolio.equity,
            positions,
        }
    }

    async fn process_signal(
        &mut self,
        signal: &trading_strategies::strategy::Signal,
        _timestamp: DateTime<Utc>,
        prices: &HashMap<Symbol, Decimal>,
    ) -> Result<()> {
        let current_price = prices
            .get(&signal.symbol)
            .ok_or_else(|| anyhow::anyhow!("No price for {}", signal.symbol))?;

        // Check position limits
        let current_positions = self.portfolio.positions.len();
        if !self.risk_manager.check_position_limit(current_positions) {
            return Ok(());
        }

        // Determine order side
        let order_side = match signal.side {
            trading_strategies::strategy::SignalSide::Buy => OrderSide::Buy,
            trading_strategies::strategy::SignalSide::Sell => OrderSide::Sell,
            trading_strategies::strategy::SignalSide::Hold => return Ok(()),
        };

        // Calculate stop loss
        let stop_loss = self.risk_manager.rules().stop_loss_pct.map(|pct| {
            let stop_distance = *current_price * pct;
            match order_side {
                OrderSide::Buy => *current_price - stop_distance,
                OrderSide::Sell => *current_price + stop_distance,
            }
        });

        // Calculate position size with ATR if available
        let atr_value = self
            .atr_calculators
            .get(&signal.symbol)
            .and_then(|atr| atr.current());

        let position_size = if let Some(stop) = stop_loss {
            self.risk_manager.calculate_position_size(
                &signal.symbol,
                *current_price,
                stop,
                self.portfolio.equity,
                atr_value,
            )
        } else {
            // Fallback: use fixed percentage
            let risk_amount = self.portfolio.equity * self.risk_manager.rules().risk_per_trade;
            (risk_amount / *current_price).floor().max(dec!(0))
        };

        if position_size <= dec!(0) {
            return Ok(());
        }

        // Create and submit order
        let order = Order::new(
            signal.symbol.clone(),
            order_side,
            OrderType::Market,
            position_size,
            None,
        );

        self.broker.submit_order(order).await?;
        Ok(())
    }

    /// Check if any positions have hit their take profit price
    /// For long positions: TP = entry_avg * (1 + take_profit_pct)
    /// On each candle: if high >= TP, generate exit order and process via broker simulator
    async fn check_take_profit_exits(
        &mut self,
        timestamp: DateTime<Utc>,
        _prices: &HashMap<Symbol, Decimal>,
    ) -> Result<()> {
        // First, collect all symbols that need TP exits (without holding borrows)
        let mut symbols_to_exit = Vec::new();
        let mut orders_to_submit = Vec::new();

        for (symbol, tp_price) in self.take_profit_prices.clone() {
            // Check if we still have this position
            if !self.portfolio.positions.contains_key(&symbol) {
                // Position already closed, remove TP tracking
                self.take_profit_prices.remove(&symbol);
                continue;
            }

            // Get current candle high price
            if let Some(candle_list) = self.candles.get(&symbol) {
                if let Some(candle) = candle_list.iter().find(|c| c.timestamp == timestamp) {
                    // For long positions, exit if high >= take profit
                    if candle.high >= tp_price {
                        // Create exit order at market price (will fill at TP or better)
                        if let Some(position) = self.portfolio.positions.get(&symbol) {
                            let exit_order = Order::new(
                                symbol.clone(),
                                OrderSide::Sell,
                                OrderType::Market, // Use market order to ensure fill
                                position.quantity,
                                None,
                            );

                            orders_to_submit.push(exit_order);
                            symbols_to_exit.push(symbol.clone());

                            // Remove TP tracking immediately since we're exiting
                            self.take_profit_prices.remove(&symbol);
                        }
                    }
                }
            }
        }

        // Submit all orders (no borrows held)
        for order in orders_to_submit {
            self.broker.submit_order(order).await?;
        }

        // Process broker fills for TP exits (collect candles first, then process)
        if !symbols_to_exit.is_empty() {
            // Collect candle data without holding references
            let mut candles_data = Vec::new();
            for symbol in &symbols_to_exit {
                if let Some(candle_list) = self.candles.get(symbol) {
                    if let Some(candle) = candle_list.iter().find(|c| c.timestamp == timestamp) {
                        candles_data.push(candle.clone());
                    }
                }
            }

            // Now process fills (no borrows held)
            for candle in candles_data {
                let fills = self.broker.process_market_data(&candle).await?;
                for trade in fills {
                    self.execute_trade(&trade)?;
                    self.trades.push(trade);
                }
            }
        }

        Ok(())
    }

    fn execute_trade(&mut self, trade: &trading_core::Trade) -> Result<()> {
        match trade.side {
            OrderSide::Buy => {
                let cost = trade.notional_value() + trade.commission;
                if self.portfolio.cash >= cost {
                    self.portfolio.cash -= cost;
                    self.portfolio
                        .add_position(trade.symbol.clone(), trade.quantity, trade.price);

                    // Set take profit price for new position
                    // TP = entry_avg * (1 + take_profit_pct)
                    if let Some(tp_pct) = self.risk_manager.rules().take_profit_pct {
                        // Get the position's average entry price (may have been updated by add_position)
                        if let Some(position) = self.portfolio.positions.get(&trade.symbol) {
                            let tp_price = position.average_price * (dec!(1) + tp_pct);
                            self.take_profit_prices
                                .insert(trade.symbol.clone(), tp_price);
                        }
                    }
                } else {
                    warn!(
                        "Insufficient cash for trade: need {}, have {}",
                        cost, self.portfolio.cash
                    );
                }
            }
            OrderSide::Sell => {
                if let Some(position) = self.portfolio.positions.get(&trade.symbol) {
                    let avg_entry_price = position.average_price;
                    let exit_price = trade.price;
                    let quantity = trade.quantity;
                    let commission = trade.commission;

                    // Calculate realized PnL: (exit_price - avg_entry) * quantity - fees
                    let realized_pnl = (exit_price - avg_entry_price) * quantity - commission;

                    // Get proceeds from sale
                    let proceeds = trade.notional_value() - commission;
                    self.portfolio.cash += proceeds;

                    // Update position: reduce quantity and update realized PnL
                    // For partial exits, cost basis remains the same (FIFO accounting)
                    if let Some(pos) = self.portfolio.positions.get_mut(&trade.symbol) {
                        // Update realized PnL
                        pos.realized_pnl += realized_pnl;

                        // Reduce quantity (cost basis stays same for remaining shares)
                        if quantity >= pos.quantity {
                            // Full exit
                            self.portfolio.positions.remove(&trade.symbol);
                            self.take_profit_prices.remove(&trade.symbol);
                        } else {
                            // Partial exit: reduce quantity, average_price stays the same
                            pos.quantity -= quantity;
                        }
                    }
                } else {
                    warn!(
                        "Sell order for symbol {} but no position exists",
                        trade.symbol
                    );
                }
            }
        }

        Ok(())
    }
}

pub struct BacktestResult {
    pub initial_capital: Decimal,
    pub final_equity: Decimal,
    pub equity_curve: Vec<(DateTime<Utc>, Decimal)>,
    pub trades: Vec<trading_core::Trade>,
    pub portfolio: Portfolio,
    pub halted: bool,
    pub halt_reason: Option<String>,
}
