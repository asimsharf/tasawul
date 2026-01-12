use async_trait::async_trait;
use thiserror::Error;
use trading_core::{Candle, Order, Trade};

#[async_trait]
pub trait Broker: Send + Sync {
    /// Submit an order
    async fn submit_order(&mut self, order: Order) -> Result<Order, BrokerError>;

    /// Cancel an order
    async fn cancel_order(&mut self, order_id: uuid::Uuid) -> Result<(), BrokerError>;

    /// Get order status
    async fn get_order_status(&self, order_id: uuid::Uuid) -> Result<Order, BrokerError>;

    /// Process market data and generate fills
    async fn process_market_data(&mut self, candle: &Candle) -> Result<Vec<Trade>, BrokerError>;
}

#[derive(Debug, Clone)]
pub struct FillModel {
    /// Slippage as fraction of price (e.g., 0.001 = 0.1%)
    pub slippage: rust_decimal::Decimal,
    /// Commission per share
    pub commission_per_share: rust_decimal::Decimal,
    /// Minimum commission
    pub min_commission: rust_decimal::Decimal,
    /// Spread as fraction of price
    pub spread: rust_decimal::Decimal,
}

impl Default for FillModel {
    fn default() -> Self {
        use rust_decimal_macros::dec;
        Self {
            slippage: dec!(0.001),             // 0.1%
            commission_per_share: dec!(0.005), // $0.005 per share
            min_commission: dec!(1.0),         // $1 minimum
            spread: dec!(0.0005),              // 0.05%
        }
    }
}

impl FillModel {
    pub fn calculate_fill_price(
        &self,
        candle: &Candle,
        side: trading_core::OrderSide,
    ) -> rust_decimal::Decimal {
        use rust_decimal_macros::dec;
        let mid_price = (candle.high + candle.low) / dec!(2);
        let slippage_amount = mid_price * self.slippage;
        let spread_amount = mid_price * self.spread;

        match side {
            trading_core::OrderSide::Buy => mid_price + slippage_amount + spread_amount,
            trading_core::OrderSide::Sell => mid_price - slippage_amount - spread_amount,
        }
    }

    pub fn calculate_commission(
        &self,
        quantity: rust_decimal::Decimal,
        _price: rust_decimal::Decimal,
    ) -> rust_decimal::Decimal {
        let commission = quantity * self.commission_per_share;
        commission.max(self.min_commission)
    }
}

#[derive(Debug, Error)]
pub enum BrokerError {
    #[error("Order not found: {0}")]
    OrderNotFound(uuid::Uuid),
    #[error("Insufficient funds")]
    InsufficientFunds,
    #[error("Market closed")]
    MarketClosed,
    #[error("Broker error: {0}")]
    Other(String),
}
