use crate::metrics::BacktestMetrics;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::fs;
use std::path::Path;
use trading_core::Trade;

pub struct BacktestReporter;

impl BacktestReporter {
    pub fn export_json(metrics: &BacktestMetrics, path: &Path) -> anyhow::Result<()> {
        let json = serde_json::to_string_pretty(metrics)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn export_csv(
        equity_curve: &[(DateTime<Utc>, Decimal)],
        _trades: &[Trade],
        path: &Path,
    ) -> anyhow::Result<()> {
        let mut csv = String::from("timestamp,equity\n");
        for (ts, equity) in equity_curve {
            csv.push_str(&format!("{},{}\n", ts.to_rfc3339(), equity));
        }
        fs::write(path, csv)?;
        Ok(())
    }

    pub fn generate_html_string(metrics: &BacktestMetrics) -> String {
        format!(
            r#"
<!DOCTYPE html>
<html>
<head>
    <title>Backtest Report</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        h1 {{ color: #333; }}
        .metrics {{ display: grid; grid-template-columns: repeat(2, 1fr); gap: 20px; }}
        .metric {{ background: #f5f5f5; padding: 15px; border-radius: 5px; }}
        .metric h3 {{ margin-top: 0; color: #666; }}
        .metric-value {{ font-size: 24px; font-weight: bold; color: #2196F3; }}
        .warning {{ background: #fff3cd; border: 1px solid #ffc107; padding: 15px; margin: 20px 0; border-radius: 5px; }}
    </style>
</head>
<body>
    <h1>Backtest Report</h1>
    <div class="warning">
        <strong>⚠️ RISK WARNING:</strong> Past performance does not guarantee future results. 
        This backtest is for educational purposes only. Trading involves substantial risk of loss.
    </div>
    <div class="metrics">
        <div class="metric">
            <h3>Initial Capital</h3>
            <div class="metric-value">${:.2}</div>
        </div>
        <div class="metric">
            <h3>Final Equity</h3>
            <div class="metric-value">${:.2}</div>
        </div>
        <div class="metric">
            <h3>Total Return</h3>
            <div class="metric-value">{:.2}%</div>
        </div>
        <div class="metric">
            <h3>CAGR</h3>
            <div class="metric-value">{:.2}%</div>
        </div>
        <div class="metric">
            <h3>Sharpe Ratio</h3>
            <div class="metric-value">{}</div>
        </div>
        <div class="metric">
            <h3>Max Drawdown</h3>
            <div class="metric-value">{:.2}%</div>
        </div>
        <div class="metric">
            <h3>Win Rate</h3>
            <div class="metric-value">{:.2}%</div>
        </div>
        <div class="metric">
            <h3>Profit Factor</h3>
            <div class="metric-value">{:.2}</div>
        </div>
        <div class="metric">
            <h3>Total Trades</h3>
            <div class="metric-value">{}</div>
        </div>
        <div class="metric">
            <h3>Winning Trades</h3>
            <div class="metric-value">{}</div>
        </div>
        <div class="metric">
            <h3>Losing Trades</h3>
            <div class="metric-value">{}</div>
        </div>
        <div class="metric">
            <h3>Avg Win</h3>
            <div class="metric-value">${:.2}</div>
        </div>
    </div>
</body>
</html>
"#,
            metrics.initial_capital,
            metrics.final_equity,
            metrics.total_return_pct * Decimal::from(100),
            metrics.cagr * Decimal::from(100),
            metrics
                .sharpe_ratio
                .map(|s| format!("{:.2}", s))
                .unwrap_or_else(|| "N/A".to_string()),
            metrics.max_drawdown_pct * Decimal::from(100),
            metrics.win_rate * Decimal::from(100),
            metrics.profit_factor,
            metrics.total_trades,
            metrics.winning_trades,
            metrics.losing_trades,
            metrics.avg_win,
        )
    }

    pub fn export_html(metrics: &BacktestMetrics, path: &Path) -> anyhow::Result<()> {
        let html = Self::generate_html_string(metrics);
        fs::write(path, html)?;
        Ok(())
    }
}
