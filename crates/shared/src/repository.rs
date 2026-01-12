use anyhow::Result;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json;
use sqlx::{PgPool, Row};
use trading_backtest::BacktestMetrics;
use trading_core::{Candle, Market, OrderSide, Symbol, Timeframe, Trade};
use uuid::Uuid;

/// Repository for backtest-related database operations
pub struct BacktestRepository {
    pool: PgPool,
}

/// Helper function to parse OrderSide from string
fn parse_order_side(s: &str) -> Result<OrderSide> {
    match s.to_uppercase().as_str() {
        "BUY" => Ok(OrderSide::Buy),
        "SELL" => Ok(OrderSide::Sell),
        _ => Err(anyhow::anyhow!("Invalid order side: {}", s)),
    }
}

impl BacktestRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Load candles from database for given symbols and date range
    pub async fn load_candles(
        &self,
        symbols: &[Symbol],
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> Result<Vec<Candle>> {
        let mut all_candles = Vec::new();

        for symbol in symbols {
            let rows = sqlx::query(
                r#"
                SELECT timestamp, open, high, low, close, volume
                FROM candles
                WHERE symbol = $1 AND market = $2 AND timeframe = $3
                  AND timestamp >= $4 AND timestamp <= $5
                ORDER BY timestamp ASC
                "#,
            )
            .bind(&symbol.ticker)
            .bind(symbol.market.as_str())
            .bind(timeframe.as_str())
            .bind(start_date)
            .bind(end_date)
            .fetch_all(&self.pool)
            .await?;

            for row in rows {
                all_candles.push(Candle::new(
                    row.get("timestamp"),
                    row.get("open"),
                    row.get("high"),
                    row.get("low"),
                    row.get("close"),
                    row.get("volume"),
                ));
            }
        }

        Ok(all_candles)
    }

    /// Create a new backtest run record
    pub async fn create_backtest_run(
        &self,
        run_id: Uuid,
        market: Market,
        strategy: &str,
        symbols: &[Symbol],
        start_date: DateTime<Utc>,
        end_date: DateTime<Utc>,
        initial_capital: Decimal,
        request_payload: serde_json::Value,
        organization_id: Option<&str>,
    ) -> Result<()> {
        let symbol_strings: Vec<String> = symbols.iter().map(|s| s.ticker.clone()).collect();
        // Convert Vec<String> to JSONB for PostgreSQL
        let symbols_json = serde_json::to_value(&symbol_strings)?;

        sqlx::query(
            r#"
            INSERT INTO backtest_runs (
                id, market, strategy, symbols, start_date, end_date,
                initial_capital, status, request_payload, "organizationId", "updatedAt"
            )
            VALUES ($1, $2, $3, $4::jsonb, $5, $6, $7, $8, $9, $10, NOW())
            "#,
        )
        .bind(run_id.to_string())
        .bind(market.as_str())
        .bind(strategy)
        .bind(symbols_json)
        .bind(start_date)
        .bind(end_date)
        .bind(initial_capital)
        .bind("queued")
        .bind(request_payload)
        .bind(organization_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Update backtest run status to completed with metrics
    pub async fn complete_backtest_run(
        &self,
        run_id: Uuid,
        _final_equity: Decimal, // Not stored in DB, kept for backward compatibility
        metrics: &BacktestMetrics,
    ) -> Result<()> {
        let metrics_json = serde_json::to_value(metrics)?;
        let run_id_str = run_id.to_string();

        // Update backtest run status
        sqlx::query(
            r#"
            UPDATE backtest_runs
            SET status = 'completed',
                completed_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(&run_id_str)
        .execute(&self.pool)
        .await?;

        // Insert or update metrics in backtest_metrics table
        sqlx::query(
            r#"
            INSERT INTO backtest_metrics (id, "backtestRunId", "metricsJson")
            VALUES (gen_random_uuid()::text, $1, $2)
            ON CONFLICT ("backtestRunId") 
            DO UPDATE SET "metricsJson" = EXCLUDED."metricsJson"
            "#,
        )
        .bind(&run_id_str)
        .bind(metrics_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Update backtest run status
    pub async fn update_backtest_status(&self, run_id: Uuid, status: &str) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE backtest_runs
            SET status = $1
            WHERE id = $2
            "#,
        )
        .bind(status)
        .bind(run_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Update backtest run status to failed with error message and attempts count
    pub async fn fail_backtest_run(
        &self,
        run_id: Uuid,
        error_message: &str,
        attempts: u32,
    ) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE backtest_runs
            SET status = 'failed',
                error_message = $1,
                attempts = $2,
                completed_at = NOW()
            WHERE id = $3
            "#,
        )
        .bind(error_message)
        .bind(attempts as i32)
        .bind(run_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Increment attempts count for a backtest run
    pub async fn increment_attempts(&self, run_id: Uuid) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE backtest_runs
            SET attempts = attempts + 1
            WHERE id = $1
            "#,
        )
        .bind(run_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Get equity curve for a backtest run
    pub async fn get_equity_curve(&self, run_id: Uuid) -> Result<Vec<(DateTime<Utc>, Decimal)>> {
        let rows = sqlx::query(
            r#"
            SELECT timestamp, equity
            FROM equity_curve
            WHERE run_id = $1
            ORDER BY timestamp ASC
            "#,
        )
        .bind(run_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| (row.get("timestamp"), row.get("equity")))
            .collect())
    }

    /// Get trades for a backtest run
    pub async fn get_trades(&self, run_id: Uuid) -> Result<Vec<Trade>> {
        let rows = sqlx::query(
            r#"
            SELECT id, order_id, symbol, market, side, quantity, price, commission, timestamp
            FROM trades
            WHERE run_id = $1
            ORDER BY timestamp ASC
            "#,
        )
        .bind(run_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let mut trades = Vec::new();
        for row in rows {
            let side_str: String = row.get("side");
            let side = parse_order_side(&side_str)?;
            let ticker: String = row.get("symbol");

            trades.push(Trade {
                id: row.get("id"),
                order_id: row.get("order_id"),
                symbol: Symbol::new(
                    row.get::<String, _>("market")
                        .parse::<Market>()
                        .map_err(|_| anyhow::anyhow!("Invalid market"))?,
                    ticker,
                ),
                side,
                quantity: row.get("quantity"),
                price: row.get("price"),
                commission: row.get("commission"),
                timestamp: row.get("timestamp"),
            });
        }

        Ok(trades)
    }

    /// Store trades for a backtest run
    pub async fn store_trades(&self, run_id: Uuid, trades: &[Trade]) -> Result<()> {
        for trade in trades {
            // Insert trade with run_id link
            sqlx::query(
                r#"
                INSERT INTO trades (
                    id, order_id, run_id, symbol, market, side, quantity, price, commission, timestamp
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
                ON CONFLICT (id) DO UPDATE
                SET quantity = EXCLUDED.quantity,
                    price = EXCLUDED.price,
                    commission = EXCLUDED.commission,
                    run_id = EXCLUDED.run_id
                "#,
            )
            .bind(trade.id)
            .bind(trade.order_id)
            .bind(run_id.to_string())
            .bind(&trade.symbol.ticker)
            .bind(trade.symbol.market.as_str())
            .bind(format!("{:?}", trade.side))
            .bind(trade.quantity)
            .bind(trade.price)
            .bind(trade.commission)
            .bind(trade.timestamp)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    /// Store equity curve points for a backtest run
    pub async fn store_equity_curve(
        &self,
        run_id: Uuid,
        equity_curve: &[(DateTime<Utc>, Decimal)],
    ) -> Result<()> {
        for (timestamp, equity) in equity_curve {
            sqlx::query(
                r#"
                INSERT INTO equity_curve (run_id, timestamp, equity)
                VALUES ($1, $2, $3)
                ON CONFLICT (run_id, timestamp) DO UPDATE
                SET equity = EXCLUDED.equity
                "#,
            )
            .bind(run_id.to_string())
            .bind(*timestamp)
            .bind(*equity)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    /// Get backtest run by ID
    pub async fn get_backtest_run(&self, run_id: Uuid) -> Result<Option<BacktestRunRow>> {
        let row = sqlx::query(
            r#"
            SELECT 
                br.id, br.market, br.strategy, br.symbols, br.start_date, br.end_date,
                br.initial_capital, br.status, br.request_payload,
                br.error_message, br.attempts, br."createdAt" as created_at, 
                br.completed_at, br.started_at, br.exec_config_name,
                bm."metricsJson" as metrics
            FROM backtest_runs br
            LEFT JOIN backtest_metrics bm ON br.id = bm."backtestRunId"
            WHERE br.id = $1
            "#,
        )
        .bind(run_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            Ok(Some(BacktestRunRow {
                id: row.get("id"),
                market: row.get("market"),
                strategy: row.get("strategy"),
                symbols: row.get("symbols"),
                start_date: row.get("start_date"),
                end_date: row.get("end_date"),
                initial_capital: row.get("initial_capital"),
                final_equity: None, // final_equity column doesn't exist, can be derived from metrics if needed
                status: row.get("status"),
                metrics: row.get("metrics"),
                request_payload: row.get("request_payload"),
                error_message: row.get("error_message"),
                attempts: row.get("attempts"),
                created_at: row.get("created_at"),
                completed_at: row.get("completed_at"),
                started_at: row.get("started_at"),
                exec_config_name: row.get("exec_config_name"),
            }))
        } else {
            Ok(None)
        }
    }

    /// Get distinct symbols for a market from candles table with search and pagination
    pub async fn list_symbols(
        &self,
        market: Market,
        search: Option<String>,
        limit: u32,
        offset: u32,
    ) -> Result<SymbolListResult> {
        use sqlx::Row;

        let search_pattern = search.map(|s| format!("%{}%", s));

        let query = if let Some(ref pattern) = search_pattern {
            sqlx::query(
                r#"
                SELECT 
                    symbol,
                    MIN(timestamp) as first_ts,
                    MAX(timestamp) as last_ts,
                    COUNT(*) as rows
                FROM candles
                WHERE market = $1 AND symbol ILIKE $2
                GROUP BY symbol
                ORDER BY symbol
                LIMIT $3 OFFSET $4
                "#,
            )
            .bind(market.as_str())
            .bind(pattern)
            .bind(limit as i64)
            .bind(offset as i64)
        } else {
            sqlx::query(
                r#"
                SELECT 
                    symbol,
                    MIN(timestamp) as first_ts,
                    MAX(timestamp) as last_ts,
                    COUNT(*) as rows
                FROM candles
                WHERE market = $1
                GROUP BY symbol
                ORDER BY symbol
                LIMIT $2 OFFSET $3
                "#,
            )
            .bind(market.as_str())
            .bind(limit as i64)
            .bind(offset as i64)
        };

        let rows = query.fetch_all(&self.pool).await?;

        let items: Vec<SymbolInfo> = rows
            .into_iter()
            .map(|row| SymbolInfo {
                symbol: row.get("symbol"),
                market: market.as_str().to_string(),
                first_ts: row.get("first_ts"),
                last_ts: row.get("last_ts"),
                rows: row.get::<i64, _>("rows") as u64,
            })
            .collect();

        Ok(SymbolListResult {
            market: market.as_str().to_string(),
            items,
            limit,
            offset,
        })
    }

    /// List backtest runs with filters and pagination
    pub async fn list_backtest_runs(
        &self,
        filters: BacktestRunFilters,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<BacktestRunSummary>> {
        use sqlx::Row;

        // Use parameterized query with NULL checks for optional filters
        let rows = sqlx::query(
            r#"
            SELECT 
                id, market, strategy, symbols, start_date, end_date,
                initial_capital, status, "createdAt" as created_at, "updatedAt" as updated_at, completed_at
            FROM backtest_runs
            WHERE ($1::text IS NULL OR status = $1)
              AND ($2::text IS NULL OR market = $2)
              AND ($3::timestamptz IS NULL OR "createdAt" >= $3)
              AND ($4::timestamptz IS NULL OR "createdAt" <= $4)
            ORDER BY "createdAt" DESC
            LIMIT $5 OFFSET $6
            "#,
        )
        .bind(filters.status.as_deref())
        .bind(filters.market.as_ref().map(|m| m.as_str()))
        .bind(filters.start_date_from)
        .bind(filters.start_date_to)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| BacktestRunSummary {
                id: row.get("id"),
                market: row.get("market"),
                strategy: row.get("strategy"),
                symbols: row.get("symbols"),
                start_date: row.get("start_date"),
                end_date: row.get("end_date"),
                initial_capital: row.get("initial_capital"),
                status: row.get("status"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
                completed_at: row.get("completed_at"),
            })
            .collect())
    }

    /// Get trades for a backtest run with pagination
    pub async fn get_trades_paginated(
        &self,
        run_id: Uuid,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<TradeDto>> {
        let rows = sqlx::query(
            r#"
            SELECT id, order_id, symbol, market, side, quantity, price, commission, timestamp
            FROM trades
            WHERE run_id = $1
            ORDER BY timestamp ASC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(run_id.to_string())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let mut trades = Vec::new();
        for row in rows {
            let side_str: String = row.get("side");
            let side = parse_order_side(&side_str)?;

            trades.push(TradeDto {
                id: row.get("id"),
                order_id: row.get("order_id"),
                symbol: row.get("symbol"),
                market: row.get("market"),
                side: format!("{:?}", side),
                quantity: row.get("quantity"),
                price: row.get("price"),
                commission: row.get("commission"),
                timestamp: row.get("timestamp"),
            });
        }

        Ok(trades)
    }

    /// Get equity curve with optional fields
    pub async fn get_equity_curve_detailed(&self, run_id: Uuid) -> Result<Vec<EquityPointDto>> {
        use sqlx::Row;

        let rows = sqlx::query(
            r#"
            SELECT timestamp, equity, cash, drawdown_pct
            FROM equity_curve
            WHERE run_id = $1
            ORDER BY timestamp ASC
            "#,
        )
        .bind(run_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| EquityPointDto {
                timestamp: row.get("timestamp"),
                equity: row.get("equity"),
                cash: row.get("cash"),
                drawdown_pct: row.get("drawdown_pct"),
            })
            .collect())
    }

    /// Update backtest status with timestamps
    pub async fn update_backtest_status_with_timestamps(
        &self,
        run_id: Uuid,
        status: &str,
        started_at: Option<DateTime<Utc>>,
        completed_at: Option<DateTime<Utc>>,
    ) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE backtest_runs
            SET status = $1,
                started_at = COALESCE($2, started_at),
                completed_at = COALESCE($3, completed_at),
                "updatedAt" = NOW()
            WHERE id = $4
            "#,
        )
        .bind(status)
        .bind(started_at)
        .bind(completed_at)
        .bind(run_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Store equity curve with optional fields
    pub async fn store_equity_curve_detailed(
        &self,
        run_id: Uuid,
        equity_curve: &[(DateTime<Utc>, Decimal, Option<Decimal>, Option<Decimal>)],
    ) -> Result<()> {
        for (timestamp, equity, cash, drawdown_pct) in equity_curve {
            sqlx::query(
                r#"
                INSERT INTO equity_curve (run_id, timestamp, equity, cash, drawdown_pct)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (run_id, timestamp) DO UPDATE
                SET equity = EXCLUDED.equity,
                    cash = EXCLUDED.cash,
                    drawdown_pct = EXCLUDED.drawdown_pct
                "#,
            )
            .bind(run_id.to_string())
            .bind(*timestamp)
            .bind(*equity)
            .bind(cash)
            .bind(drawdown_pct)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct BacktestRunFilters {
    pub status: Option<String>,
    pub market: Option<Market>,
    pub start_date_from: Option<DateTime<Utc>>,
    pub start_date_to: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SymbolInfo {
    pub symbol: String,
    pub market: String,
    pub first_ts: DateTime<Utc>,
    pub last_ts: DateTime<Utc>,
    pub rows: u64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SymbolListResult {
    pub market: String,
    pub items: Vec<SymbolInfo>,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BacktestRunSummary {
    pub id: Uuid,
    pub market: String,
    pub strategy: String,
    pub symbols: Vec<String>,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: Decimal,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TradeDto {
    pub id: Uuid,
    pub order_id: Uuid,
    pub symbol: String,
    pub market: String,
    pub side: String,
    pub quantity: Decimal,
    pub price: Decimal,
    pub commission: Decimal,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EquityPointDto {
    pub timestamp: DateTime<Utc>,
    pub equity: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cash: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drawdown_pct: Option<Decimal>,
}

// Helper structs for database rows
#[derive(Debug)]
pub struct BacktestRunRow {
    pub id: Uuid,
    pub market: String,
    pub strategy: String,
    pub symbols: Vec<String>,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub initial_capital: Decimal,
    pub final_equity: Option<Decimal>,
    pub status: String,
    pub metrics: Option<serde_json::Value>,
    pub request_payload: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub attempts: i32,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub exec_config_name: Option<String>,
}
