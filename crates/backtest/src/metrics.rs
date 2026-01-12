use chrono::{DateTime, Utc};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, MathematicalOps};
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use trading_core::{Symbol, Trade};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestMetrics {
    pub initial_capital: Decimal,
    pub final_equity: Decimal,
    pub total_return: Decimal,
    pub total_return_pct: Decimal,
    pub cagr: Decimal,
    pub sharpe_ratio: Option<Decimal>,
    pub sortino_ratio: Option<Decimal>,
    pub max_drawdown: Decimal,
    pub max_drawdown_pct: Decimal,
    pub win_rate: Decimal,
    pub profit_factor: Decimal,
    pub total_trades: usize,
    pub winning_trades: usize,
    pub losing_trades: usize,
    pub avg_win: Decimal,
    pub avg_loss: Decimal,
    pub exposure: Decimal,
    pub turnover: Decimal,
}

impl BacktestMetrics {
    pub fn calculate(
        equity_curve: &[(DateTime<Utc>, Decimal)],
        trades: &[Trade],
        initial_capital: Decimal,
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
    ) -> Self {
        let final_equity = equity_curve
            .last()
            .map(|(_, e)| *e)
            .unwrap_or(initial_capital);
        let total_return = final_equity - initial_capital;
        let total_return_pct = if initial_capital > dec!(0) {
            total_return / initial_capital
        } else {
            dec!(0)
        };

        // CAGR
        let years = (end_date - start_date).num_seconds() as f64 / (365.25 * 24.0 * 3600.0);
        let cagr = if years > 0.0 && initial_capital > dec!(0) {
            let ratio = final_equity / initial_capital;
            // CAGR = (final/initial)^(1/years) - 1
            let ratio_f64 = ratio.to_f64().unwrap_or(1.0);
            let cagr_f64 = ratio_f64.powf(1.0 / years) - 1.0;
            Decimal::from_f64_retain(cagr_f64).unwrap_or(dec!(0))
        } else {
            dec!(0)
        };

        // Sharpe ratio (simplified: using equity curve returns)
        let returns: Vec<Decimal> = equity_curve
            .windows(2)
            .map(|w| {
                if w[0].1 > dec!(0) {
                    (w[1].1 - w[0].1) / w[0].1
                } else {
                    dec!(0)
                }
            })
            .collect();

        let sharpe = if returns.len() > 1 {
            let mean: Decimal = returns.iter().sum::<Decimal>() / Decimal::from(returns.len());
            let variance: Decimal = returns
                .iter()
                .map(|r| (*r - mean) * (*r - mean))
                .sum::<Decimal>()
                / Decimal::from(returns.len());
            let std_dev = variance.sqrt().unwrap_or(dec!(0));
            if std_dev > dec!(0) {
                let sqrt_252 = Decimal::from_f64_retain(252.0_f64.sqrt()).unwrap_or(dec!(1));
                Some(mean / std_dev * sqrt_252) // Annualized
            } else {
                None
            }
        } else {
            None
        };

        // Sortino ratio (downside deviation only)
        let downside_returns: Vec<Decimal> =
            returns.iter().filter(|r| **r < dec!(0)).cloned().collect();
        let sortino = if downside_returns.len() > 1 {
            let mean: Decimal = returns.iter().sum::<Decimal>() / Decimal::from(returns.len());
            let downside_variance: Decimal =
                downside_returns.iter().map(|r| *r * *r).sum::<Decimal>()
                    / Decimal::from(downside_returns.len());
            let downside_std = downside_variance.sqrt().unwrap_or(dec!(0));
            if downside_std > dec!(0) {
                let sqrt_252 = Decimal::from_f64_retain(252.0_f64.sqrt()).unwrap_or(dec!(1));
                Some(mean / downside_std * sqrt_252)
            } else {
                None
            }
        } else {
            None
        };

        // Max drawdown
        let mut peak = initial_capital;
        let mut max_dd = dec!(0);
        for (_, equity) in equity_curve {
            if *equity > peak {
                peak = *equity;
            }
            let dd = peak - *equity;
            if dd > max_dd {
                max_dd = dd;
            }
        }
        let max_dd_pct = if peak > dec!(0) {
            max_dd / peak
        } else {
            dec!(0)
        };

        // Trade statistics using realized PnL calculation
        // Match buy/sell pairs using FIFO to calculate round-trip PnL
        let total_trades = trades.len();
        let mut winning_trades = 0;
        let mut losing_trades = 0;
        let mut total_profit = dec!(0);
        let mut total_loss = dec!(0);

        // Group trades by symbol to calculate PnL per round trip
        // Track entry prices and quantities using FIFO
        let mut positions: HashMap<Symbol, Vec<(Decimal, Decimal)>> = HashMap::new();

        for trade in trades {
            match trade.side {
                trading_core::OrderSide::Buy => {
                    // Add to position tracking (FIFO queue)
                    let entry = positions
                        .entry(trade.symbol.clone())
                        .or_insert_with(Vec::new);
                    entry.push((trade.price, trade.quantity));
                }
                trading_core::OrderSide::Sell => {
                    // Match with entry using FIFO
                    if let Some(entries) = positions.get_mut(&trade.symbol) {
                        let mut remaining_qty = trade.quantity;
                        let mut trade_pnl = dec!(0);
                        let entries: &mut Vec<(Decimal, Decimal)> = entries;

                        while remaining_qty > dec!(0) && !entries.is_empty() {
                            let (entry_price, entry_qty) = entries[0];
                            let qty_to_close = remaining_qty.min(entry_qty);

                            // Calculate realized PnL: (exit_price - entry_price) * qty - fees
                            // Allocate commission proportionally
                            let commission_alloc = trade.commission * qty_to_close / trade.quantity;
                            let pnl = (trade.price - entry_price) * qty_to_close - commission_alloc;

                            trade_pnl += pnl;
                            remaining_qty -= qty_to_close;

                            if entry_qty <= qty_to_close {
                                entries.remove(0);
                            } else {
                                entries[0] = (entry_price, entry_qty - qty_to_close);
                            }
                        }

                        // Count as winning/losing trade based on PnL
                        if trade_pnl > dec!(0) {
                            winning_trades += 1;
                            total_profit += trade_pnl;
                        } else if trade_pnl < dec!(0) {
                            losing_trades += 1;
                            total_loss += trade_pnl.abs();
                        }
                    }
                }
            }
        }

        let win_rate = if total_trades > 0 {
            Decimal::from(winning_trades) / Decimal::from(total_trades)
        } else {
            dec!(0)
        };

        let profit_factor = if total_loss > dec!(0) {
            total_profit / total_loss
        } else if total_profit > dec!(0) {
            dec!(1000) // Arbitrary large number
        } else {
            dec!(0)
        };

        let avg_win = if winning_trades > 0 {
            total_profit / Decimal::from(winning_trades)
        } else {
            dec!(0)
        };

        let avg_loss = if losing_trades > 0 {
            total_loss / Decimal::from(losing_trades)
        } else {
            dec!(0)
        };

        // Exposure and turnover (simplified)
        let exposure = equity_curve.iter().map(|(_, e)| *e).sum::<Decimal>()
            / Decimal::from(equity_curve.len().max(1));

        let turnover = if initial_capital > dec!(0) {
            let total_volume: Decimal = trades.iter().map(|t| t.notional_value()).sum();
            total_volume / initial_capital
        } else {
            dec!(0)
        };

        Self {
            initial_capital,
            final_equity,
            total_return,
            total_return_pct,
            cagr,
            sharpe_ratio: sharpe,
            sortino_ratio: sortino,
            max_drawdown: max_dd,
            max_drawdown_pct: max_dd_pct,
            win_rate,
            profit_factor,
            total_trades,
            winning_trades,
            losing_trades,
            avg_win,
            avg_loss,
            exposure,
            turnover,
        }
    }
}
