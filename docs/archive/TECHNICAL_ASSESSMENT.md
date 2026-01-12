# Technical Assessment: Multi-Market Trading Platform

**Date:** 2024  
**Reviewer:** Senior Staff Engineer  
**Scope:** Complete codebase analysis and gap identification

---

## Step 1: What Is Implemented

### Architecture

**Workspace Structure:**
- 9 crates: `core`, `data`, `strategies`, `risk`, `backtest`, `execution`, `api`, `cli`, `shared`
- Clear separation: domain types (`core`), data layer (`data`), business logic (`strategies`, `risk`, `execution`), infrastructure (`api`, `cli`)
- Workspace dependencies managed centrally in root `Cargo.toml`

**Core Domain Model:**
- `Market`: Enum (US, TADAWUL) with `FromStr` implementation
- `Symbol`: Market + ticker identifier
- `Candle`: OHLCV with timestamp, validation
- `Order`: Full order lifecycle (Pending → Submitted → Filled/PartiallyFilled/Cancelled/Rejected)
  - Supports Market, Limit, Stop, StopLimit order types
  - Tracks filled quantity, average fill price
- `Trade`: Executed trade with commission, links to order
- `Portfolio`: Cash + positions (HashMap<Symbol, Position>), equity calculation
  - Position averaging on adds
  - Realized PnL tracking (simplified - see gaps)
- `RiskRules`: Configurable risk parameters (risk per trade, max positions, drawdown limits, stop/take-profit, ATR sizing)

### Markets

**Supported Markets:**
- US: MarketConfig with NYSE hours (9:30-16:00 ET), hardcoded holidays
- TADAWUL: MarketConfig with Saudi hours (10:00-15:00 AST), hardcoded holidays

**Market-Specific Rules:**
- `MarketConfig`: Per-market timezone strings, trading sessions, tick sizes, holidays
- `Calendar`: Wraps MarketConfig, provides `is_trading_day()`, `next_trading_day()`, `prev_trading_day()`
- Weekend handling: US (Sat/Sun), TADAWUL (Fri/Sat)
- **Timezone handling:** Simplified - `is_session_open()` uses UTC timestamps directly, comment notes need for `chrono-tz` in production

**Tadawul-Specific:**
- Daily price limits: 10% up/down from previous close
- Limit enforcement in `ExecutionSimulator::calculate_daily_limits()`
- Configurable buy/sell behavior at limits via `ExecutionConfig`

### Data Layer

**Ingestion Pipeline:**
- `IngestionPipeline`: Fetches from `DataProvider`, runs quality checks, stores in TimescaleDB
- `DataQualityCheck`: Detects missing candles, duplicates, outliers (price validation)
- Database: TimescaleDB hypertable on `candles` table, partitioned by timestamp
- Schema: `candles`, `orders`, `trades`, `backtest_runs` (with JSONB metrics)

**Data Providers:**
- `DataProvider` trait: `fetch_ohlcv()`, `fetch_actions()` (corporate actions)
- `USProvider`: **STUB** - generates random walk mock data
- `TadawulProvider`: **STUB** - generates random walk mock data
- Corporate actions: Trait exists, providers return empty Vec

**Calendar:**
- `Calendar`: Wraps `MarketConfig`, provides trading day utilities
- Holiday handling: Hardcoded in `MarketConfig::us()` and `MarketConfig::tadawul()`
- No external calendar provider integration

### Execution & Realism

**ExecutionSimulator:**
- Session-aware: `is_session_open()` check before processing fills
- Gap handling: `FillPolicy::NextOpen` implemented (default), `Close` supported, `VWAP` enum exists but not implemented
- Volume participation: `calculate_max_fillable_quantity()` limits fills to `max_participation_rate * candle.volume`
- Partial fills: Configurable, remaining quantity tracked in order
- Dynamic slippage: `calculate_volatility()` from prior candles (rolling returns, NO LOOK-AHEAD), `calculate_dynamic_slippage()` applies multiplier
- Spread modeling: Bid-ask spread applied to fills (buy: +spread/2, sell: -spread/2)
- Commission: Per-share + minimum, calculated in `calculate_commission()`
- Tadawul limits: `calculate_daily_limits()` from prev_close, blocks fills when limits hit
- Order type handling: Market (mid-price), Limit (limit price), Stop (stop price), StopLimit (both)

**PaperBroker:**
- Uses `ExecutionSimulator` internally
- Maintains `prior_candles` HashMap per symbol (20-candle rolling window)
- Tracks `prev_closes` per symbol for gap/limit detection
- Persists orders/trades to database (optional, via `Option<PgPool>`)
- `process_market_data_with_symbol()`: Filters orders by symbol, processes through simulator

**No Look-Ahead Guarantees:**
- Volatility: Calculated from `prior_candles` only (filtered `timestamp < current_candle.timestamp`)
- Volume participation: Uses current candle volume only
- Daily limits: Uses `prev_close` (previous candle's close)
- Session checks: Uses current timestamp only

### Backtesting

**BacktestEngine:**
- Event-driven: Loads all data upfront, processes timestamps chronologically
- No look-ahead: `build_strategy_context()` filters candles to `timestamp <= current_time`
- Calendar integration: Skips non-trading days in main loop
- Risk guards: `DrawdownGuard` checks max drawdown, daily loss limits
- Portfolio accounting: Updates equity each timestamp, executes trades, tracks positions
- Metrics: Calculated post-run via `BacktestMetrics::calculate()`

**Metrics Produced:**
- Returns: Total return, CAGR
- Risk-adjusted: Sharpe ratio, Sortino ratio
- Drawdown: Max drawdown (absolute, percentage)
- Trade stats: Win rate, profit factor, avg win/loss, total/winning/losing trades
- Exposure/turnover: Simplified calculations

**Risk Management Enforced:**
- Position limits: `check_position_limit()` before order creation
- Position sizing: `PositionSizer` with ATR-based or stop-loss-based sizing
- Drawdown guard: `DrawdownGuard` halts on max drawdown or daily loss limit
- Stop loss: Calculated from `RiskRules.stop_loss_pct`, passed to position sizer
- Take profit: Defined in `RiskRules` but not enforced (no automatic exit)

### API & CLI

**CLI (`trading-cli`):**
- `ingest`: Fetches data via provider, stores in DB, supports multiple symbols
- `backtest`: Full end-to-end backtest:
  - Loads execution config (TOML or market default)
  - Creates `PaperBroker` with `ExecutionSimulator`
  - Runs `BacktestEngine`
  - Calculates metrics
  - Exports JSON, CSV, HTML reports
- `report`: **STUB** - just logs "not yet fully implemented"

**API (`trading-api`):**
- `GET /markets`: Returns hardcoded market list
- `GET /symbols`: Returns hardcoded symbol list (STUB)
- `POST /backtests`: Validates request (market, symbols, dates, capital), returns 202 with UUID (**STUB** - doesn't actually queue/run backtest)
- `GET /backtests/:id`: Returns 404 (**STUB** - not implemented)
- `GET /reports/:id`: Returns 404 (**STUB** - not implemented)
- `GET /health`: Returns "OK"

**Current Limitations:**
- API backtest endpoint doesn't execute backtests (only validates)
- No async job queue for backtest execution
- No persistence of backtest runs in API
- Report endpoints not wired to database

### Testing & Correctness

**Unit Tests:**
- `crates/core/src/portfolio.rs`: Portfolio accounting invariants (cash + positions = equity)
- `crates/core/src/market.rs`: Market parsing, trading day logic
- `crates/execution/src/simulator_test.rs`: 
  - No look-ahead volatility test
  - Session-aware fills test
  - Tadawul daily limits test
  - Volume participation test
  - Dynamic slippage test
  - Accounting invariants test

**Integration Tests:**
- None found

**Invariants Protected:**
- No look-ahead: Tests verify volatility uses only prior candles
- Portfolio accounting: Tests verify equity = cash + positions value
- Session awareness: Tests verify no fills outside sessions
- Tadawul limits: Tests verify buy/sell blocking at limits

---

## Step 2: Gaps & Limitations

### Data Realism Gaps

1. **No Real Data Providers**
   - `USProvider` and `TadawulProvider` generate random walk mock data
   - No integration with real APIs (Alpha Vantage, Polygon, Yahoo Finance, etc.)
   - Corporate actions always return empty (splits, dividends not handled)

2. **Hardcoded Holidays**
   - US/Tadawul holidays hardcoded in `MarketConfig::us()` and `MarketConfig::tadawul()`
   - No external calendar provider (e.g., tradingeconomics, market calendars)
   - Holidays only for 2024, not dynamic

3. **Simplified Timezone Handling**
   - `is_session_open()` uses UTC timestamps directly, doesn't convert to market timezone
   - Comment in code: "In production, use chrono-tz for proper timezone conversion"
   - `chrono-tz` dependency exists but not used in session checks

4. **No Data Validation Beyond Basic Checks**
   - `DataQualityCheck` only checks missing/duplicates/outliers
   - No adjustment for splits/dividends
   - No handling of bad ticks, flash crashes, data corrections

### Execution Realism Gaps

5. **VWAP Fill Policy Not Implemented**
   - `FillPolicy::VWAP` enum exists but `ExecutionSimulator` doesn't implement it
   - Only `NextOpen` and `Close` are functional
   - VWAP would require intraday tick data or volume-weighted price approximation

6. **No Order Book Simulation**
   - Fills use candle mid-price `(high + low) / 2` for market orders
   - No bid/ask spread simulation beyond simple basis points
   - No order book depth, no queue position modeling

7. **Simplified Market Impact**
   - Volume participation limits order size but doesn't model price impact
   - No Almgren-Chriss or similar market impact models
   - Large orders don't move price (only limited by participation rate)

8. **ATR Not Calculated**
   - `RiskRules.use_atr_sizing` exists, `PositionSizer` accepts ATR parameter
   - But `BacktestEngine::process_signal()` passes `None` for ATR (comment: "ATR not calculated here for simplicity")
   - ATR-based position sizing never actually used

9. **No Short Selling**
   - Portfolio only tracks long positions (`add_position`, `remove_position`)
   - Sell orders require existing position (no shorting)
   - No margin/leverage support

10. **Take Profit Not Enforced**
    - `RiskRules.take_profit_pct` defined but never checked
    - No automatic exit when take profit hit
    - Only stop loss is enforced (via position sizing)

11. **Fill Price Simplification**
    - Market orders use `(high + low) / 2` - doesn't account for order direction
    - Buy orders should tend toward high, sell orders toward low
    - No intraday price path simulation

### Strategy / Alpha Gaps

12. **Single Strategy Implementation**
    - Only `TrendFollowingStrategy` (MA crossover) exists
    - No strategy library, no strategy comparison framework
    - No multi-strategy portfolio support

13. **No Feature Engineering Utilities**
    - Strategies calculate indicators inline (MA, volatility)
    - No shared indicator library (RSI, MACD, Bollinger Bands, etc.)
    - No feature store for reusable calculations

14. **No Signal Filtering/Ranking**
    - Strategies return all signals, no filtering by strength/confidence
    - No signal ranking, no portfolio-level signal aggregation
    - All signals executed if within position limits

15. **No Position Management Logic**
    - No trailing stops
    - No position scaling (add to winners, reduce losers)
    - No rebalancing logic
    - No correlation-based position limits

### Portfolio-Level Gaps

16. **Simplified Realized PnL**
    - `Portfolio::remove_position()` returns average price but doesn't calculate realized PnL
    - `execute_trade()` comment: "Update realized PnL (simplified)" - but no actual calculation
    - `Position` struct has `realized_pnl` field but it's never updated

17. **No Multi-Currency Support**
    - Portfolio assumes single currency (USD for US, SAR for Tadawul)
    - No FX conversion, no multi-currency accounting

18. **No Margin/Leverage**
    - Portfolio is cash-only (no margin, no leverage)
    - No borrowing costs, no margin calls
    - No short selling (see gap #9)

19. **No Position-Level Risk Metrics**
    - No per-position VaR, no correlation matrix
    - No sector/concentration limits
    - No portfolio-level beta calculation

### Infrastructure / Product Gaps

20. **API Not Fully Wired**
    - `POST /backtests` validates but doesn't execute (returns 202 with UUID)
    - `GET /backtests/:id` returns 404
    - `GET /reports/:id` returns 404
    - No async job queue, no background workers

21. **No Backtest Persistence**
    - CLI saves reports to filesystem but doesn't persist to `backtest_runs` table
    - API doesn't store backtest requests/results
    - No backtest history, no comparison across runs

22. **No Walk-Forward Analysis**
    - Backtest runs single period, no walk-forward optimization
    - No out-of-sample testing framework
    - No parameter optimization

23. **Limited Reporting**
    - HTML report is basic (no charts, no trade-by-trade analysis)
    - CSV only exports equity curve, not trades
    - No performance attribution (which symbols/strategies contributed to returns)

24. **No Integration Tests**
    - Unit tests exist but no end-to-end integration tests
    - No test that verifies full backtest flow (ingest → backtest → metrics)
    - No test that verifies no look-ahead across full pipeline

25. **No Real-Time Capabilities**
    - No WebSocket support for live market data
    - No real-time order execution
    - No live portfolio monitoring

26. **No Authentication/Authorization**
    - API endpoints are public
    - No user management, no API keys
    - No rate limiting

---

## Step 3: Next Steps (Ranked by Priority)

### Phase 1: Highest ROI / Correctness

**1.1 Implement Real Data Providers** (High Complexity)
- **Why:** Mock data invalidates all backtest results. Real data is prerequisite for any meaningful analysis.
- **Impact:** Results realism (critical)
- **Changes:**
  - `crates/data/src/providers/us.rs`: Integrate Alpha Vantage, Polygon, or Yahoo Finance API
  - `crates/data/src/providers/tadawul.rs`: Integrate Tadawul API or data vendor
  - Add API key management, rate limiting, retry logic
  - Handle API errors, data gaps, adjustments
- **Complexity:** High (API integration, error handling, data normalization)

**1.2 Fix Timezone Handling** (Medium Complexity)
- **Why:** Current session checks are incorrect for non-UTC markets. Trades may execute at wrong times.
- **Impact:** Results realism (critical)
- **Changes:**
  - `crates/core/src/market.rs`: Use `chrono-tz` to convert UTC → market timezone in `is_session_open()`
  - `crates/core/src/market.rs`: Fix `next_session_open()` to use proper timezone conversion
  - Update all session checks to use timezone-aware timestamps
- **Complexity:** Medium (timezone conversion logic, edge cases around DST)

**1.3 Implement ATR Calculation** (Low Complexity)
- **Why:** ATR-based position sizing is configured but never used. Missing feature that's already designed.
- **Impact:** Results realism (moderate)
- **Changes:**
  - `crates/backtest/src/engine.rs`: Add ATR calculation in `process_signal()` or `build_strategy_context()`
  - Calculate ATR from prior candles (True Range = max(high-low, |high-prev_close|, |low-prev_close|))
  - Pass ATR to `calculate_position_size()` instead of `None`
- **Complexity:** Low (straightforward calculation, already integrated in risk manager)

**1.4 Wire API Backtest Execution** (Medium Complexity)
- **Why:** API is incomplete - endpoints exist but don't work. Blocks productization.
- **Impact:** Usability (high)
- **Changes:**
  - `crates/api/src/handlers.rs`: Implement actual backtest execution in `create_backtest()`
  - Store backtest request in `backtest_runs` table with status "queued"
  - Either: synchronous execution (blocking) or async job queue (preferred)
  - `get_backtest()`: Load from database, return results
  - `get_report()`: Load metrics, generate report
- **Complexity:** Medium (async job queue adds complexity, but synchronous is simpler)

**1.5 Fix Realized PnL Tracking** (Low Complexity)
- **Why:** Portfolio accounting is incomplete. Can't track actual performance accurately.
- **Impact:** Results realism (moderate)
- **Changes:**
  - `crates/backtest/src/engine.rs`: Calculate realized PnL in `execute_trade()` when position closed
  - `crates/core/src/portfolio.rs`: Update `Position.realized_pnl` on partial/full exits
  - Track cost basis vs exit price, accumulate realized PnL
- **Complexity:** Low (straightforward accounting)

**1.6 Add Integration Tests** (Medium Complexity)
- **Why:** No verification that full pipeline works end-to-end. Risk of regressions.
- **Impact:** Correctness (high)
- **Changes:**
  - `crates/backtest/tests/`: Add integration test that runs full backtest
  - Test no look-ahead across full pipeline (data → strategy → execution → portfolio)
  - Test session handling, gap handling, limits
  - Test portfolio accounting invariants
- **Complexity:** Medium (requires test data setup, mocking providers)

### Phase 2: Alpha Improvement

**2.1 Implement VWAP Fill Policy** (Medium Complexity)
- **Why:** VWAP is more realistic than NextOpen for large orders. Already in config, just needs implementation.
- **Impact:** Results realism (moderate)
- **Changes:**
  - `crates/execution/src/simulator.rs`: Implement VWAP calculation in `simulate_fill()`
  - Approximate VWAP from candle: `(open + high + low + close) / 4` or use volume-weighted if available
  - Apply VWAP when `FillPolicy::VWAP` selected
- **Complexity:** Medium (requires volume-weighted price approximation)

**2.2 Add Indicator Library** (Medium Complexity)
- **Why:** Strategies duplicate indicator calculations. Shared library enables faster strategy development.
- **Impact:** Alpha improvement (high - enables more strategies)
- **Changes:**
  - `crates/strategies/src/indicators.rs`: Create indicator module
  - Implement: RSI, MACD, Bollinger Bands, ATR, ADX, etc.
  - Ensure all indicators use only past data (no look-ahead)
  - Update `TrendFollowingStrategy` to use shared indicators
- **Complexity:** Medium (multiple indicators, testing each)

**2.3 Add More Strategies** (Low-Medium Complexity)
- **Why:** Single strategy limits alpha exploration. More strategies enable comparison.
- **Impact:** Alpha improvement (high)
- **Changes:**
  - `crates/strategies/src/`: Add mean reversion, momentum, pairs trading strategies
  - Use indicator library from 2.2
  - Register in CLI/API
- **Complexity:** Low-Medium (depends on strategy complexity)

**2.4 Implement Take Profit Enforcement** (Low Complexity)
- **Why:** Take profit is defined but never checked. Missing risk management feature.
- **Impact:** Results realism (moderate)
- **Changes:**
  - `crates/backtest/src/engine.rs`: Check take profit in main loop (similar to stop loss)
  - Create exit order when take profit hit
  - Track take profit price per position
- **Complexity:** Low (similar to stop loss logic)

**2.5 Add Position Management** (Medium Complexity)
- **Why:** No trailing stops, no position scaling. Limits strategy sophistication.
- **Impact:** Alpha improvement (moderate)
- **Changes:**
  - `crates/risk/src/`: Add trailing stop logic
  - `crates/backtest/src/engine.rs`: Check trailing stops each timestamp
  - Add position scaling rules (add to winners, reduce losers)
- **Complexity:** Medium (requires position-level state tracking)

### Phase 3: Scalability & Productization

**3.1 Add Async Job Queue for Backtests** (High Complexity)
- **Why:** Long-running backtests block API. Need async execution for production.
- **Impact:** Scalability (high)
- **Changes:**
  - Add job queue (Redis-based or in-memory)
  - `crates/api/src/handlers.rs`: Queue backtest job, return immediately
  - Background worker: Poll queue, execute backtests, update status
  - WebSocket or polling endpoint for status updates
- **Complexity:** High (requires async infrastructure, worker management)

**3.2 Persist Backtest Runs** (Low Complexity)
- **Why:** CLI saves to filesystem but not database. API needs persistence.
- **Impact:** Usability (moderate)
- **Changes:**
  - `crates/cli/src/commands.rs`: Save backtest run to `backtest_runs` table
  - `crates/api/src/handlers.rs`: Load from database in `get_backtest()`
  - Store metrics as JSONB, link to trades/orders
- **Complexity:** Low (straightforward database operations)

**3.3 Enhance Reporting** (Medium Complexity)
- **Why:** Current HTML report is basic. Need charts, trade analysis, attribution.
- **Impact:** Usability (moderate)
- **Changes:**
  - `crates/backtest/src/reporter.rs`: Add chart generation (use plotting library)
  - Add trade-by-trade analysis, drawdown chart, equity curve chart
  - Add performance attribution (per-symbol, per-strategy contribution)
- **Complexity:** Medium (requires plotting library, data aggregation)

**3.4 Add Authentication/Authorization** (Medium Complexity)
- **Why:** API is public. Need security for production.
- **Impact:** Security (high)
- **Changes:**
  - Add JWT or API key authentication
  - Add user management (or simple API key store)
  - Add rate limiting
  - Protect endpoints with auth middleware
- **Complexity:** Medium (standard auth patterns, but requires user management)

**3.5 Add Walk-Forward Analysis** (High Complexity)
- **Why:** Single-period backtests can overfit. Walk-forward validates robustness.
- **Impact:** Results realism (high)
- **Changes:**
  - `crates/backtest/src/`: Add walk-forward engine
  - Split data into in-sample/out-of-sample periods
  - Run multiple backtests, aggregate results
  - Parameter optimization framework
- **Complexity:** High (requires optimization logic, multiple backtest orchestration)

### Phase 4: Advanced Research (Optional)

**4.1 Add Short Selling Support** (High Complexity)
- **Why:** Enables more strategies (pairs, market neutral). Requires margin system.
- **Impact:** Alpha improvement (moderate)
- **Changes:**
  - `crates/core/src/portfolio.rs`: Add short positions (negative quantity or separate tracking)
  - `crates/execution/src/simulator.rs`: Allow sells without existing position
  - Add margin requirements, borrowing costs
  - Update accounting (short PnL calculation)
- **Complexity:** High (requires margin system, borrowing logic, accounting changes)

**4.2 Implement Order Book Simulation** (High Complexity)
- **Why:** More realistic fills. Requires tick-level data or order book modeling.
- **Impact:** Results realism (moderate)
- **Changes:**
  - `crates/execution/src/`: Add order book model (bid/ask levels, depth)
  - Simulate order matching, queue position
  - Requires tick data or sophisticated modeling
- **Complexity:** High (requires order book data or complex modeling)

**4.3 Add Market Impact Models** (High Complexity)
- **Why:** Large orders move price. Current model only limits size, doesn't impact price.
- **Impact:** Results realism (moderate)
- **Changes:**
  - `crates/execution/src/`: Implement Almgren-Chriss or similar
  - Model price impact as function of order size, volatility, volume
  - Update fill price based on market impact
- **Complexity:** High (requires market microstructure research, calibration)

**4.4 Multi-Strategy Portfolio** (Medium Complexity)
- **Why:** Enable running multiple strategies simultaneously, portfolio-level optimization.
- **Impact:** Alpha improvement (moderate)
- **Changes:**
  - `crates/backtest/src/engine.rs`: Support multiple strategies
  - Aggregate signals, handle conflicts
  - Portfolio-level risk limits across strategies
- **Complexity:** Medium (requires signal aggregation, conflict resolution)

---

## Summary

**Strengths:**
- Solid architecture with clear separation of concerns
- Execution simulation is sophisticated (session-aware, volume participation, dynamic slippage, Tadawul limits)
- No look-ahead bias is well-protected (tests, chronological processing, prior-candle-only calculations)
- Risk management is comprehensive (position sizing, drawdown guards, stop loss)

**Critical Gaps:**
- No real data (mock data only)
- Timezone handling is incorrect (uses UTC directly)
- API not fully wired (endpoints return stubs)
- ATR not calculated (despite being configured)
- Realized PnL not tracked properly

**Recommended Immediate Actions:**
1. Integrate real data provider (Alpha Vantage or similar)
2. Fix timezone handling with `chrono-tz`
3. Implement ATR calculation
4. Wire API backtest execution
5. Add integration tests

The platform has a strong foundation but needs real data and a few correctness fixes before it can produce meaningful backtest results.

