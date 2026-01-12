# Architecture Documentation

## Overview

The trading platform is built as a modular Rust workspace with clear separation of concerns. Each crate has a specific responsibility and can be extended independently.

## Core Principles

1. **No Look-Ahead Bias**: All backtesting processes data chronologically. Strategies only see data up to the current timestamp.
2. **Modularity**: Providers and brokers are trait-based, allowing easy swapping of implementations.
3. **Safety**: Explicit risk warnings and comprehensive risk management at every level.
4. **Performance**: Rust's zero-cost abstractions and async runtime for high throughput.

## Module Architecture

### `crates/core`

**Purpose**: Domain types and business logic primitives.

**Key Types**:
- `Market`: Enum for supported markets (US, TADAWUL)
- `Symbol`: Market + ticker identifier
- `Candle`: OHLCV data point
- `Order`: Trading order with status tracking
- `Trade`: Executed trade record
- `Portfolio`: Portfolio state with positions and cash
- `RiskRules`: Risk management configuration

**Extension Points**: None (core domain)

### `crates/data`

**Purpose**: Data ingestion, providers, and calendar management.

**Key Components**:
- `DataProvider` trait: Abstract interface for market data
- `USProvider`: Stub implementation for US market
- `TadawulProvider`: Stub implementation for Tadawul market
- `IngestionPipeline`: Stores candles in TimescaleDB
- `Calendar`: Trading day calculation per market
- `DataQualityCheck`: Validates data integrity

**Extension Points**:
- Implement `DataProvider` for new data sources
- Add calendar providers for holiday data
- Extend quality checks

### `crates/strategies`

**Purpose**: Strategy engine and signal generation.

**Key Components**:
- `Strategy` trait: Abstract strategy interface
- `TrendFollowingStrategy`: Baseline MA crossover strategy
- `StrategyContext`: Context passed to strategies (prevents look-ahead)

**Extension Points**:
- Implement `Strategy` for new trading strategies
- Add feature engineering utilities
- Add signal filtering/ranking

### `crates/risk`

**Purpose**: Risk management and position sizing.

**Key Components**:
- `RiskManager`: Orchestrates risk checks
- `PositionSizer`: Calculates position sizes based on risk rules
- `DrawdownGuard`: Monitors and halts trading on drawdown limits

**Extension Points**:
- Add new position sizing algorithms
- Extend risk rules
- Add portfolio-level risk metrics

### `crates/backtest`

**Purpose**: Event-driven backtesting engine.

**Key Components**:
- `BacktestEngine`: Main backtest orchestrator
- `BacktestMetrics`: Performance metrics calculation
- `BacktestReporter`: Export results (JSON, CSV, HTML)

**Key Features**:
- Chronological event processing
- Realistic fill modeling (slippage, fees, spread)
- Portfolio-level accounting
- Comprehensive metrics

**Extension Points**:
- Add new metrics
- Extend reporting formats
- Add walk-forward analysis

### `crates/execution`

**Purpose**: Order execution and broker interfaces with realistic microstructure simulation.

**Key Components**:
- `Broker` trait: Abstract broker interface
- `PaperBroker`: Simulated broker for backtesting/paper trading
- `ExecutionSimulator`: Realistic execution simulation with:
  - Session-aware trading (only fills during market hours)
  - Gap handling (next-open fills for orders placed outside sessions)
  - Tadawul daily price limits (limit up/down protection)
  - Liquidity-aware fills with volume participation limits
  - Dynamic slippage based on volatility (calculated from prior candles only, no look-ahead)
- `ExecutionConfig`: Per-market execution configuration
- `FillModel`: Legacy fill model (deprecated in favor of ExecutionSimulator)

**Extension Points**:
- Implement `Broker` for live brokers (Interactive Brokers, Alpaca, etc.)
- Add order routing logic
- Extend fill models
- Add more sophisticated slippage models
- Add VWAP fill policy implementation

### `crates/api`

**Purpose**: REST API server using Axum.

**Endpoints**:
- `GET /markets`: List supported markets
- `GET /symbols?market=...`: List symbols for a market
- `POST /backtests`: Create a backtest
- `GET /backtests/{id}`: Get backtest results
- `GET /reports/{id}`: Get backtest report

**Extension Points**:
- Add authentication/authorization
- Add WebSocket support for real-time updates
- Add more endpoints

### `crates/cli`

**Purpose**: Command-line interface for platform operations.

**Commands**:
- `ingest`: Ingest market data
- `backtest`: Run a backtest
- `report`: Generate reports

**Extension Points**:
- Add more commands
- Add interactive mode
- Add configuration management

## Data Flow

### Backtest Flow

```
1. CLI/API receives backtest request
2. Load market data via DataProvider (all data loaded upfront, but processed chronologically)
3. Initialize BacktestEngine with:
   - Strategy
   - RiskManager
   - PaperBroker
   - Portfolio
4. For each timestamp (chronological order):
   a. Update portfolio with current prices
   b. Check risk guards (drawdown, daily loss)
   c. Process market data through broker (fill orders)
   d. Generate strategy signals (using only data <= current timestamp)
   e. Execute signals (create orders)
   f. Record equity curve point
5. Calculate metrics
6. Export reports
```

### Data Ingestion Flow

```
1. CLI receives ingest command
2. Create appropriate DataProvider (US or Tadawul)
3. Fetch OHLCV data from provider
4. Run data quality checks
5. Store in TimescaleDB hypertable
```

## Database Schema

### `candles` (TimescaleDB hypertable)
- Primary key: (symbol, market, timeframe, timestamp)
- Partitioned by timestamp for efficient time-series queries

### `orders`
- Tracks all orders (pending, filled, cancelled)
- Links to trades

### `trades`
- Executed trades with fill details
- Links to orders

### `backtest_runs`
- Metadata for backtest runs
- Stores metrics as JSONB

## Preventing Look-Ahead Bias

1. **Data Loading**: All historical data is loaded upfront, but sorted and processed chronologically.
2. **Strategy Context**: Strategies receive only candles with `timestamp <= current_time`.
3. **Signal Generation**: Signals are generated at each timestamp using only past data.
4. **Order Execution**: Orders are filled based on current candle, not future candles.
5. **Execution Simulation**: 
   - Volatility for dynamic slippage is calculated from prior candles only (rolling window)
   - Volume participation uses only current candle volume (no future volume)
   - Daily price limits use previous close, not future prices
   - Session checks use current timestamp, not future timestamps

## Execution Simulation

The platform includes a sophisticated execution simulator that models real-world trading conditions:

### Session-Aware Trading
- Orders placed outside trading sessions are queued (if configured) or rejected
- Fills only occur during market hours
- Supports multiple trading sessions per day (e.g., pre-market, regular, after-hours)

### Gap Handling
- Orders placed at day close are filled at next session open (configurable fill policy)
- Prevents unrealistic fills across gaps
- Supports `NextOpen`, `Close`, and `VWAP` fill policies

### Tadawul Daily Price Limits
- Implements Tadawul's 10% daily price limit rule
- When limit up is hit: buys are blocked (configurable), sells fill at limit
- When limit down is hit: sells are blocked (configurable), buys fill at limit
- Limits calculated from previous close (no look-ahead)

### Liquidity-Aware Fills
- **Volume Participation**: Orders are limited to a configurable percentage of candle volume (e.g., 5%)
- **Partial Fills**: Large orders are partially filled based on available liquidity
- **Dynamic Slippage**: Slippage increases with volatility (calculated from rolling returns of prior candles)
- **Spread Modeling**: Bid-ask spread applied to fills

### Configuration
Execution behavior is configured per-market via TOML files:
- `config/us_exec.toml`: US market execution settings
- `config/tadawul_exec.toml`: Tadawul market execution settings

Key configuration options:
- `max_participation_rate`: Maximum order size as fraction of candle volume
- `slippage_bps_base`: Base slippage in basis points
- `slippage_vol_multiplier`: Volatility multiplier for dynamic slippage
- `spread_bps`: Bid-ask spread in basis points
- `allow_partial_fills`: Whether to allow partial order fills
- `tadawul_daily_limit_percent`: Daily price limit for Tadawul (typically 10%)

## Risk Management Flow

1. **Pre-Trade Checks**:
   - Position limits
   - Available capital
   - Risk per trade limits

2. **Position Sizing**:
   - Based on risk rules (e.g., 0.5% of portfolio)
   - ATR-based or stop-loss based

3. **Post-Trade Monitoring**:
   - Daily loss limits
   - Maximum drawdown
   - Position concentration

4. **Halt Conditions**:
   - Drawdown exceeds limit
   - Daily loss exceeds limit
   - Manual halt

## Extension Guide

### Adding a New Market

1. Add market variant to `Market` enum in `crates/core/src/market.rs`
2. Create `MarketConfig` for the market
3. Implement `DataProvider` for the market
4. Update calendar logic if needed

### Adding a New Strategy

1. Implement `Strategy` trait
2. Add to `crates/strategies/src/`
3. Register in CLI/API

### Adding a Live Broker

1. Implement `Broker` trait
2. Handle authentication/authorization
3. Map broker-specific order types
4. Handle real-time market data

## Testing Strategy

- **Unit Tests**: Test individual components in isolation
- **Integration Tests**: Test data flow through the system
- **Property Tests**: Use proptest for critical components (portfolio accounting, risk calculations)
- **No-Leakage Tests**: Verify strategies don't see future data

## Performance Considerations

- TimescaleDB for efficient time-series queries
- Async/await for I/O-bound operations
- In-memory processing for backtests
- Batch database operations where possible

## Security Considerations

- No hardcoded credentials
- Environment variables for sensitive data
- Input validation on all API endpoints
- SQL injection prevention via sqlx (parameterized queries)

## Future Enhancements

- Real-time market data streaming
- Multi-strategy portfolio optimization
- Machine learning strategy integration
- Advanced order types (iceberg, TWAP, etc.)
- Performance attribution analysis
- Walk-forward optimization

