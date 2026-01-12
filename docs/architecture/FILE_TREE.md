# File Tree

```
Tadawul/
├── Cargo.toml                    # Workspace configuration
├── docker-compose.yml            # Docker Compose setup
├── .gitignore
├── .env.example                  # Environment variables template
├── Makefile                      # Convenience commands
├── README.md                     # Main documentation
├── ARCHITECTURE.md               # Architecture documentation
│
├── config/                       # Market configurations
│   ├── us.toml
│   └── tadawul.toml
│
├── migrations/                   # Database migrations
│   ├── 001_create_candles.sql
│   ├── 002_create_orders.sql
│   ├── 003_create_trades.sql
│   └── 004_create_backtest_runs.sql
│
└── crates/
    ├── core/                     # Domain types
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── market.rs        # Market enum, MarketConfig
    │       ├── symbol.rs        # Symbol type
    │       ├── candle.rs         # Candle, Timeframe
    │       ├── order.rs          # Order, OrderSide, OrderStatus
    │       ├── trade.rs          # Trade
    │       ├── portfolio.rs      # Portfolio, Position
    │       └── risk.rs           # RiskRules
    │
    ├── data/                     # Data providers and ingestion
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── provider.rs      # DataProvider trait
    │       ├── calendar.rs       # Calendar engine
    │       ├── ingestion.rs     # IngestionPipeline
    │       ├── quality.rs        # DataQualityCheck
    │       └── providers/
    │           ├── mod.rs
    │           ├── us.rs         # USProvider stub
    │           └── tadawul.rs     # TadawulProvider stub
    │
    ├── strategies/               # Strategy engine
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── strategy.rs     # Strategy trait
    │       └── trend.rs         # TrendFollowingStrategy
    │
    ├── risk/                     # Risk management
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── manager.rs        # RiskManager
    │       ├── sizing.rs         # PositionSizer
    │       └── guard.rs         # DrawdownGuard
    │
    ├── backtest/                 # Backtesting engine
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── engine.rs        # BacktestEngine
    │       ├── metrics.rs       # BacktestMetrics
    │       └── reporter.rs      # BacktestReporter
    │
    ├── execution/                # Execution and brokers
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── broker.rs         # Broker trait, FillModel
    │       └── paper.rs          # PaperBroker
    │
    ├── api/                      # REST API server
    │   ├── Cargo.toml
    │   └── src/
    │       ├── main.rs
    │       └── handlers.rs      # API handlers
    │
    ├── cli/                      # CLI tool
    │   ├── Cargo.toml
    │   └── src/
    │       ├── main.rs
    │       └── commands.rs       # CLI commands
    │
    └── shared/                   # Shared utilities
        ├── Cargo.toml
        └── src/
            └── lib.rs
```

## Key Files

### Core Domain
- `crates/core/src/market.rs`: Market abstraction with US and TADAWUL support
- `crates/core/src/portfolio.rs`: Portfolio accounting with position tracking
- `crates/core/src/risk.rs`: Risk rules configuration

### Data Layer
- `crates/data/src/provider.rs`: Trait for data providers (extensible)
- `crates/data/src/providers/us.rs`: US market data provider stub
- `crates/data/src/providers/tadawul.rs`: Tadawul market data provider stub
- `crates/data/src/ingestion.rs`: TimescaleDB ingestion pipeline

### Strategy
- `crates/strategies/src/trend.rs`: Baseline trend-following strategy (MA crossover)

### Risk Management
- `crates/risk/src/manager.rs`: Risk manager orchestrator
- `crates/risk/src/sizing.rs`: Position sizing algorithms
- `crates/risk/src/guard.rs`: Drawdown and daily loss guards

### Backtesting
- `crates/backtest/src/engine.rs`: Event-driven backtest engine (no look-ahead)
- `crates/backtest/src/metrics.rs`: Performance metrics calculation
- `crates/backtest/src/reporter.rs`: Report generation (JSON, CSV, HTML)

### Execution
- `crates/execution/src/broker.rs`: Broker trait (extensible for live brokers)
- `crates/execution/src/paper.rs`: Paper trading broker

### API & CLI
- `crates/api/src/main.rs`: Axum API server
- `crates/cli/src/main.rs`: CLI entry point
- `crates/cli/src/commands.rs`: CLI command implementations

### Infrastructure
- `docker-compose.yml`: PostgreSQL + TimescaleDB + Redis setup
- `migrations/`: Database schema migrations
- `config/`: Market configuration files

