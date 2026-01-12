use crate::symbol::Symbol;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: Uuid,
    pub order_id: Uuid,
    pub symbol: Symbol,
    pub side: crate::order::OrderSide,
    pub quantity: Decimal,
    pub price: Decimal,
    pub commission: Decimal,
    pub timestamp: DateTime<Utc>,
}

impl Trade {
    pub fn new(
        order_id: Uuid,
        symbol: Symbol,
        side: crate::order::OrderSide,
        quantity: Decimal,
        price: Decimal,
        commission: Decimal,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            order_id,
            symbol,
            side,
            quantity,
            price,
            commission,
            timestamp: Utc::now(),
        }
    }

    pub fn notional_value(&self) -> Decimal {
        self.quantity * self.price
    }

    pub fn net_value(&self) -> Decimal {
        self.notional_value() - self.commission
    }
}
