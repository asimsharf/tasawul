use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal_macros::dec;
use sqlx::{PgPool, Row};
use std::path::PathBuf;
use tracing::info;
use trading_backtest::{BacktestConfig, BacktestEngine, BacktestMetrics, BacktestReporter};
use trading_core::{Market, MarketConfig, RiskRules, Symbol, Timeframe};
use trading_data::{
    Calendar, DatabaseProvider, IngestionPipeline, StooqProvider, TadawulCsvProvider,
    TadawulProvider, USProvider,
};
use trading_execution::{ExecutionConfig, FillModel, PaperBroker};
use trading_shared::BacktestRepository;
use trading_strategies::TrendFollowingStrategy;

pub async fn ingest(
    pool: &PgPool,
    market_str: &str,
    symbols_str: &str,
    start_str: &str,
    end_str: &str,
    timeframe_str: &str,
    provider_str: &str,
    csv_path: Option<&str>,
) -> anyhow::Result<()> {
    let market = Market::from_str(market_str)
        .ok_or_else(|| anyhow::anyhow!("Invalid market: {}", market_str))?;

    let timeframe = Timeframe::from_str(timeframe_str)
        .ok_or_else(|| anyhow::anyhow!("Invalid timeframe: {}", timeframe_str))?;

    let start = parse_date(start_str)?;
    let end = parse_date(end_str)?;

    let symbols: Vec<Symbol> = symbols_str
        .split(',')
        .map(|s| Symbol::new(market, s.trim()))
        .collect();

    // Select provider based on argument
    let provider: Box<dyn trading_data::DataProvider> =
        match (market, provider_str.to_lowercase().as_str()) {
            (Market::US, "stooq") => {
                info!("Using Stooq provider for US market");
                Box::new(StooqProvider::new())
            }
            (Market::US, "stub") | (Market::US, _) => {
                info!("Using stub provider for US market");
                Box::new(USProvider::new())
            }
            (Market::TADAWUL, "csv") => {
                // Get CSV path from argument, environment, or use default
                let csv_path = csv_path
                    .map(|s| s.to_string())
                    .or_else(|| std::env::var("TADAWUL_CSV_PATH").ok())
                    .unwrap_or_else(|| "./data/tadawul".to_string());
                info!("Using CSV provider for TADAWUL market from: {}", csv_path);
                Box::new(TadawulCsvProvider::new(csv_path))
            }
            (Market::TADAWUL, _) => {
                info!("Using stub provider for TADAWUL market");
                Box::new(TadawulProvider::new())
            }
        };

    let pipeline = IngestionPipeline::new(pool.clone());

    let mut total_rows = 0;
    for symbol in &symbols {
        info!("Ingesting data for {}", symbol);
        let count = pipeline
            .ingest(&*provider, symbol, start, end, timeframe)
            .await?;
        total_rows += count;
    }

    // Print comprehensive DB summary after ingestion
    info!("Ingestion complete: {} total rows inserted", total_rows);
    info!("");
    info!("Database Summary:");
    info!("{:-<80}", "");

    for symbol in &symbols {
        let row = sqlx::query(
            r#"
            SELECT 
                COUNT(*) as count,
                MIN(timestamp) as min_ts,
                MAX(timestamp) as max_ts
            FROM candles
            WHERE symbol = $1 AND market = $2 AND timeframe = $3
            "#,
        )
        .bind(&symbol.ticker)
        .bind(symbol.market.as_str())
        .bind(timeframe.as_str())
        .fetch_one(pool)
        .await?;

        let count: i64 = row.get("count");
        let min_ts: Option<DateTime<Utc>> = row.get("min_ts");
        let max_ts: Option<DateTime<Utc>> = row.get("max_ts");

        if count > 0 {
            info!(
                "  {}: {} candles | {} to {}",
                symbol,
                count,
                min_ts
                    .map(|ts| ts.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "N/A".to_string()),
                max_ts
                    .map(|ts| ts.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "N/A".to_string())
            );
        } else {
            info!("  {}: No data found", symbol);
        }
    }
    info!("{:-<80}", "");
    Ok(())
}

pub async fn backtest(
    pool: &PgPool,
    market_str: &str,
    strategy_str: &str,
    symbols_str: &str,
    start_str: &str,
    end_str: &str,
    exec_config_path: Option<&str>,
) -> anyhow::Result<()> {
    let market = Market::from_str(market_str)
        .ok_or_else(|| anyhow::anyhow!("Invalid market: {}", market_str))?;

    let start = parse_date(start_str)?;
    let end = parse_date(end_str)?;

    let symbols: Vec<Symbol> = symbols_str
        .split(',')
        .map(|s| Symbol::new(market, s.trim()))
        .collect();

    let market_config = match market {
        Market::US => MarketConfig::us(),
        Market::TADAWUL => MarketConfig::tadawul(),
    };
    let calendar = Calendar::new(market_config.clone());

    let strategy: Box<dyn trading_strategies::Strategy> = match strategy_str {
        "trend_v1" => Box::new(TrendFollowingStrategy::default()),
        _ => return Err(anyhow::anyhow!("Unknown strategy: {}", strategy_str)),
    };

    let risk_rules = RiskRules::default();

    // Load execution config
    let exec_config = if let Some(config_path) = exec_config_path {
        load_exec_config(config_path)?
    } else {
        // Use default config for market
        match market {
            Market::US => ExecutionConfig::us(),
            Market::TADAWUL => ExecutionConfig::tadawul(),
        }
    };

    let broker = Box::new(PaperBroker::new(
        Some(pool.clone()),
        exec_config,
        market_config.clone(),
    ));

    // Keep FillModel for BacktestConfig (legacy compatibility)
    let fill_model = FillModel::default();

    let initial_capital = dec!(100000);
    let config = BacktestConfig {
        market,
        symbols: symbols.clone(),
        start_date: start,
        end_date: end,
        timeframe: Timeframe::Day1,
        initial_capital,
        risk_rules: risk_rules.clone(),
        fill_model,
    };

    let mut engine = BacktestEngine::new(config, calendar, broker, strategy);

    // Use DatabaseProvider to load candles from DB
    let provider = DatabaseProvider::new(pool.clone(), market);

    info!("Running backtest...");
    let result = engine.run(&provider).await?;

    // Calculate metrics
    let metrics = BacktestMetrics::calculate(
        &result.equity_curve,
        &result.trades,
        result.initial_capital,
        start,
        end,
    );

    // Create repository and persist to database
    let repo = BacktestRepository::new(pool.clone());
    let run_id = uuid::Uuid::new_v4();

    // Create request payload
    let request_payload = serde_json::json!({
        "market": market_str,
        "strategy": strategy_str,
        "symbols": symbols_str,
        "start_date": start_str,
        "end_date": end_str,
        "initial_capital": initial_capital.to_string(),
    });

    // Create backtest run record
    repo.create_backtest_run(
        run_id,
        market,
        strategy_str,
        &symbols,
        start,
        end,
        initial_capital,
        request_payload,
        None, // CLI doesn't have organization context
    )
    .await?;

    // Store trades and equity curve
    repo.store_trades(run_id, &result.trades).await?;
    repo.store_equity_curve(run_id, &result.equity_curve)
        .await?;

    // Update status to completed
    repo.complete_backtest_run(run_id, result.final_equity, &metrics)
        .await?;

    // Export reports to files (for CLI convenience)
    let base_path = PathBuf::from(format!("reports/{}", run_id));
    std::fs::create_dir_all(&base_path)?;

    BacktestReporter::export_json(&metrics, &base_path.join("metrics.json"))?;
    BacktestReporter::export_csv(
        &result.equity_curve,
        &result.trades,
        &base_path.join("equity.csv"),
    )?;
    BacktestReporter::export_html(&metrics, &base_path.join("report.html"))?;

    info!("Backtest complete. Run ID: {}", run_id);
    info!("Reports saved to: {}", base_path.display());
    info!("Final equity: ${:.2}", result.final_equity);
    info!("Total return: {:.2}%", metrics.total_return_pct * dec!(100));
    info!("CAGR: {:.2}%", metrics.cagr * dec!(100));
    info!("Max drawdown: {:.2}%", metrics.max_drawdown_pct * dec!(100));
    info!("Backtest persisted to database with run_id: {}", run_id);

    Ok(())
}

pub async fn report(_pool: &PgPool, _run_id: &str) -> anyhow::Result<()> {
    // STUB: Load and display report
    info!("Report generation not yet fully implemented");
    Ok(())
}

pub async fn verify_db(pool: &PgPool, market_str: &str, symbols_str: &str) -> anyhow::Result<()> {
    let market = Market::from_str(market_str)
        .ok_or_else(|| anyhow::anyhow!("Invalid market: {}", market_str))?;

    let symbols: Vec<Symbol> = symbols_str
        .split(',')
        .map(|s| Symbol::new(market, s.trim()))
        .collect();

    info!("Verifying database contents for {} market", market_str);

    for symbol in &symbols {
        let row = sqlx::query(
            r#"
            SELECT 
                COUNT(*) as count,
                MIN(timestamp) as min_ts,
                MAX(timestamp) as max_ts
            FROM candles
            WHERE symbol = $1 AND market = $2
            "#,
        )
        .bind(&symbol.ticker)
        .bind(market_str)
        .fetch_one(pool)
        .await?;

        let count: i64 = row.get("count");
        let min_ts: Option<DateTime<Utc>> = row.get("min_ts");
        let max_ts: Option<DateTime<Utc>> = row.get("max_ts");

        if count > 0 {
            info!(
                "  {}: {} candles, {} to {}",
                symbol,
                count,
                min_ts
                    .map(|ts| ts.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "N/A".to_string()),
                max_ts
                    .map(|ts| ts.format("%Y-%m-%d").to_string())
                    .unwrap_or_else(|| "N/A".to_string())
            );
        } else {
            info!("  {}: No data found", symbol);
        }
    }

    Ok(())
}

pub async fn create_api_key(pool: &PgPool, label: &str) -> anyhow::Result<()> {
    use sha2::{Digest, Sha256};
    use uuid::Uuid;

    // Generate a random API key
    let api_key = Uuid::new_v4().to_string();

    // Hash the key
    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());

    // Store in database
    sqlx::query(
        r#"
        INSERT INTO api_keys (key_hash, user_label)
        VALUES ($1, $2)
        "#,
    )
    .bind(&key_hash)
    .bind(label)
    .execute(pool)
    .await?;

    info!("API key created successfully!");
    info!("Label: {}", label);
    info!("API Key: {}", api_key);
    info!("⚠️  IMPORTANT: Save this key now. It cannot be retrieved later.");
    info!("Use it in requests with header: X-API-Key: {}", api_key);

    Ok(())
}

fn parse_date(s: &str) -> anyhow::Result<DateTime<Utc>> {
    let date = NaiveDate::parse_from_str(s, "%Y-%m-%d")?;
    let datetime = date
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| anyhow::anyhow!("Invalid date"))?;
    Ok(DateTime::from_naive_utc_and_offset(datetime, Utc))
}

fn load_exec_config(path: &str) -> anyhow::Result<ExecutionConfig> {
    let contents = std::fs::read_to_string(path)?;
    let config: ExecutionConfig = toml::from_str(&contents)
        .map_err(|e| anyhow::anyhow!("Failed to parse execution config: {}", e))?;
    Ok(config)
}

pub async fn migrate(pool: &PgPool) -> anyhow::Result<()> {
    use sqlx::migrate::Migrator;
    use std::path::PathBuf;

    info!("Running database migrations...");

    // Use absolute path to avoid path resolution issues
    // Try to get absolute path from current working directory
    let migrations_dir = std::env::current_dir()
        .ok()
        .and_then(|cwd| {
            let path = cwd.join("migrations");
            if path.exists() {
                Some(path.canonicalize().unwrap_or(path))
            } else {
                None
            }
        })
        .or_else(|| {
            // Fallback: try relative to CARGO_MANIFEST_DIR
            std::env::var("CARGO_MANIFEST_DIR")
                .ok()
                .map(|manifest_dir| PathBuf::from(manifest_dir).join("../../migrations"))
        })
        .unwrap_or_else(|| {
            // Last resort: relative path
            PathBuf::from("./migrations")
        });

    info!("Using migrations directory: {}", migrations_dir.display());
    let migrator = Migrator::new(migrations_dir).await?;
    migrator.run(pool).await?;

    info!("Migrations completed successfully!");
    Ok(())
}
