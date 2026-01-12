use crate::symbol::Symbol;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub symbol: Symbol,
    pub quantity: Decimal,
    pub average_price: Decimal,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
}

impl Position {
    pub fn new(symbol: Symbol, quantity: Decimal, average_price: Decimal) -> Self {
        Self {
            symbol,
            quantity,
            average_price,
            unrealized_pnl: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
        }
    }

    pub fn market_value(&self, current_price: Decimal) -> Decimal {
        self.quantity * current_price
    }

    pub fn cost_basis(&self) -> Decimal {
        self.quantity * self.average_price
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Portfolio {
    pub cash: Decimal,
    pub positions: HashMap<Symbol, Position>,
    pub equity: Decimal,
    pub initial_capital: Decimal,
    pub last_updated: DateTime<Utc>,
}

impl Portfolio {
    pub fn new(initial_capital: Decimal) -> Self {
        Self {
            cash: initial_capital,
            positions: HashMap::new(),
            equity: initial_capital,
            initial_capital,
            last_updated: Utc::now(),
        }
    }

    pub fn update_equity(&mut self, prices: &HashMap<Symbol, Decimal>) {
        let positions_value: Decimal = self
            .positions
            .iter()
            .map(|(symbol, pos)| {
                prices
                    .get(symbol)
                    .map(|price| pos.market_value(*price))
                    .unwrap_or(pos.cost_basis())
            })
            .sum();

        self.equity = self.cash + positions_value;
        self.last_updated = Utc::now();
    }

    pub fn add_position(&mut self, symbol: Symbol, quantity: Decimal, price: Decimal) {
        match self.positions.get_mut(&symbol) {
            Some(pos) => {
                let total_cost = pos.cost_basis() + (quantity * price);
                let total_quantity = pos.quantity + quantity;
                if total_quantity > Decimal::ZERO {
                    pos.average_price = total_cost / total_quantity;
                    pos.quantity = total_quantity;
                }
            }
            None => {
                self.positions
                    .insert(symbol.clone(), Position::new(symbol, quantity, price));
            }
        }
    }

    /// Remove position (or reduce quantity for partial exit)
    /// Returns the average entry price of the removed quantity
    ///
    /// Note: For partial exits, the average_price of remaining shares stays the same
    /// (FIFO accounting). Realized PnL should be calculated and added before calling this.
    pub fn remove_position(&mut self, symbol: &Symbol, quantity: Decimal) -> Option<Decimal> {
        if let Some(pos) = self.positions.get_mut(&symbol) {
            let avg_price = pos.average_price;
            if quantity >= pos.quantity {
                // Full exit
                self.positions.remove(symbol);
                Some(avg_price)
            } else {
                // Partial exit - reduce quantity, average price stays the same
                pos.quantity -= quantity;
                Some(avg_price)
            }
        } else {
            None
        }
    }

    /// Reduce position quantity and update realized PnL
    /// This is the preferred method for exits as it handles accounting correctly
    pub fn reduce_position(
        &mut self,
        symbol: &Symbol,
        quantity: Decimal,
        exit_price: Decimal,
        commission: Decimal,
    ) -> Option<Decimal> {
        if let Some(pos) = self.positions.get_mut(&symbol) {
            let avg_entry_price = pos.average_price;
            let exit_quantity = quantity.min(pos.quantity);

            // Calculate realized PnL: (exit_price - avg_entry) * quantity - fees
            let realized_pnl = (exit_price - avg_entry_price) * exit_quantity - commission;

            // Update realized PnL
            pos.realized_pnl += realized_pnl;

            // Reduce quantity
            if exit_quantity >= pos.quantity {
                // Full exit
                self.positions.remove(symbol);
                Some(avg_entry_price)
            } else {
                // Partial exit - reduce quantity, average price stays the same
                pos.quantity -= exit_quantity;
                Some(avg_entry_price)
            }
        } else {
            None
        }
    }

    /// Get total realized PnL across all positions
    pub fn total_realized_pnl(&self) -> Decimal {
        self.positions.values().map(|pos| pos.realized_pnl).sum()
    }

    pub fn total_return(&self) -> Decimal {
        if self.initial_capital > Decimal::ZERO {
            (self.equity - self.initial_capital) / self.initial_capital
        } else {
            Decimal::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::market::Market;

    #[test]
    fn test_portfolio_accounting() {
        use rust_decimal_macros::dec;
        let mut portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new(Market::US, "AAPL");

        // Buy position
        portfolio.cash -= dec!(10000);
        portfolio.add_position(symbol.clone(), dec!(100), dec!(100));

        assert_eq!(portfolio.cash, dec!(90000));
        assert_eq!(portfolio.positions.len(), 1);

        // Update equity
        let mut prices = HashMap::new();
        prices.insert(symbol.clone(), dec!(110));
        portfolio.update_equity(&prices);

        assert_eq!(portfolio.equity, dec!(101000)); // 90000 cash + 11000 position value
    }

    #[test]
    fn test_portfolio_invariants() {
        use rust_decimal_macros::dec;
        let mut portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new(Market::US, "AAPL");

        portfolio.add_position(symbol.clone(), dec!(100), dec!(100));
        let mut prices = HashMap::new();
        prices.insert(symbol, dec!(100));
        portfolio.update_equity(&prices);

        // Equity should equal cash + positions value
        let positions_value: Decimal = portfolio.positions.values().map(|p| p.cost_basis()).sum();
        assert_eq!(portfolio.equity, portfolio.cash + positions_value);
    }

    #[test]
    fn test_partial_exit_realized_pnl() {
        use rust_decimal_macros::dec;
        let mut portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new(Market::US, "AAPL");

        // Buy 100 shares at $100
        portfolio.cash -= dec!(10000);
        portfolio.add_position(symbol.clone(), dec!(100), dec!(100));

        assert_eq!(
            portfolio.positions.get(&symbol).unwrap().quantity,
            dec!(100)
        );
        assert_eq!(
            portfolio.positions.get(&symbol).unwrap().average_price,
            dec!(100)
        );
        assert_eq!(
            portfolio.positions.get(&symbol).unwrap().realized_pnl,
            dec!(0)
        );

        // Partial exit: Sell 30 shares at $110
        let exit_price = dec!(110);
        let quantity = dec!(30);
        let commission = dec!(5);

        let proceeds = exit_price * quantity - commission;
        portfolio.cash += proceeds;

        // Calculate and update realized PnL
        if let Some(pos) = portfolio.positions.get_mut(&symbol) {
            let avg_entry = pos.average_price;
            let realized_pnl = (exit_price - avg_entry) * quantity - commission;
            pos.realized_pnl += realized_pnl;
            pos.quantity -= quantity;
        }

        // Verify: 30 shares sold at $110, entry $100, commission $5
        // Realized PnL = (110 - 100) * 30 - 5 = 300 - 5 = 295
        let position = portfolio.positions.get(&symbol).unwrap();
        assert_eq!(position.quantity, dec!(70));
        assert_eq!(position.average_price, dec!(100)); // Average price unchanged for remaining shares
        assert_eq!(position.realized_pnl, dec!(295));

        // Verify cash: 100000 - 10000 + (110 * 30 - 5) = 90000 + 3295 = 93295
        assert_eq!(portfolio.cash, dec!(93295));
    }

    #[test]
    fn test_full_exit_realized_pnl() {
        use rust_decimal_macros::dec;
        let mut portfolio = Portfolio::new(dec!(100000));
        let symbol = Symbol::new(Market::US, "AAPL");

        // Buy 100 shares at $100
        portfolio.cash -= dec!(10000);
        portfolio.add_position(symbol.clone(), dec!(100), dec!(100));

        // Full exit: Sell 100 shares at $120
        let exit_price = dec!(120);
        let quantity = dec!(100);
        let commission = dec!(10);

        let proceeds = exit_price * quantity - commission;
        portfolio.cash += proceeds;

        // Calculate and update realized PnL
        if let Some(pos) = portfolio.positions.get_mut(&symbol) {
            let avg_entry = pos.average_price;
            let realized_pnl = (exit_price - avg_entry) * quantity - commission;
            pos.realized_pnl += realized_pnl;
        }

        // Remove position
        portfolio.positions.remove(&symbol);

        // Verify cash: 100000 - 10000 + (120 * 100 - 10) = 90000 + 11990 = 101990
        assert_eq!(portfolio.cash, dec!(101990));
        assert!(!portfolio.positions.contains_key(&symbol));
    }
}
