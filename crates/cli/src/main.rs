use clap::{Parser, Subcommand};
use sqlx::PgPool;

mod commands;

#[derive(Parser)]
#[command(name = "trading-cli")]
#[command(about = "Trading platform CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Ingest market data
    Ingest {
        /// Market (US or TADAWUL)
        #[arg(long)]
        market: String,
        /// Comma-separated list of symbols
        #[arg(long)]
        symbols: String,
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        start: String,
        /// End date (YYYY-MM-DD)
        #[arg(long)]
        end: String,
        /// Timeframe (1d, 1h, etc.)
        #[arg(long, default_value = "1d")]
        timeframe: String,
        /// Data provider (stooq, csv, stub). Default: stub
        /// For US: stooq, stub
        /// For TADAWUL: csv, stub
        #[arg(long, default_value = "stub")]
        provider: String,
        /// CSV path for Tadawul CSV provider (optional)
        #[arg(long)]
        csv_path: Option<String>,
    },
    /// Run a backtest
    Backtest {
        /// Market (US or TADAWUL)
        #[arg(long)]
        market: String,
        /// Strategy name
        #[arg(long)]
        strategy: String,
        /// Comma-separated list of symbols
        #[arg(long)]
        symbols: String,
        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        start: String,
        /// End date (YYYY-MM-DD)
        #[arg(long)]
        end: String,
        /// Execution config file path (optional, uses market default if not provided)
        #[arg(long)]
        exec_config: Option<String>,
    },
    /// Generate report for a backtest run
    Report {
        /// Backtest run ID
        #[arg(long)]
        run_id: String,
    },
    /// Create an API key
    CreateApiKey {
        /// User label for the API key
        #[arg(long)]
        label: String,
    },
    /// Verify database contents
    VerifyDb {
        /// Market (US or TADAWUL)
        #[arg(long)]
        market: String,
        /// Comma-separated list of symbols
        #[arg(long)]
        symbols: String,
    },
    /// Run database migrations
    Migrate,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    // Connect to database
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5433/trading".to_string());
    let pool = PgPool::connect(&database_url).await?;

    match cli.command {
        Commands::Ingest {
            market,
            symbols,
            start,
            end,
            timeframe,
            provider,
            csv_path,
        } => {
            commands::ingest(
                &pool,
                &market,
                &symbols,
                &start,
                &end,
                &timeframe,
                &provider,
                csv_path.as_deref(),
            )
            .await?;
        }
        Commands::Backtest {
            market,
            strategy,
            symbols,
            start,
            end,
            exec_config,
        } => {
            commands::backtest(
                &pool,
                &market,
                &strategy,
                &symbols,
                &start,
                &end,
                exec_config.as_deref(),
            )
            .await?;
        }
        Commands::Report { run_id } => {
            commands::report(&pool, &run_id).await?;
        }
        Commands::CreateApiKey { label } => {
            commands::create_api_key(&pool, &label).await?;
        }
        Commands::VerifyDb { market, symbols } => {
            commands::verify_db(&pool, &market, &symbols).await?;
        }
        Commands::Migrate => {
            commands::migrate(&pool).await?;
        }
    }

    Ok(())
}
