# 📊 Data Ingestion Guide

This guide explains how to ingest market data into the database so you can run backtests.

## Prerequisites

1. **Database is running**: Make sure PostgreSQL is running (via Docker Compose)
2. **Migrations applied**: Run migrations if you haven't already:
   ```bash
   cargo run --bin trading-cli -- migrate
   ```
3. **Environment variables set**: Ensure `DATABASE_URL` is set in your `.env` file:
   ```bash
   DATABASE_URL=postgresql://postgres:postgres@localhost:5433/trading
   ```

## Basic Command Syntax

```bash
cargo run --bin trading-cli -- ingest \
  --market <MARKET> \
  --symbols <SYMBOL1,SYMBOL2,...> \
  --start <YYYY-MM-DD> \
  --end <YYYY-MM-DD> \
  --provider <PROVIDER> \
  [--timeframe <TIMEFRAME>] \
  [--csv-path <PATH>]  # Only for TADAWUL CSV provider
```

## Available Providers

### For US Market:
- **`stooq`**: Real market data from Stooq (free, no API key required)
- **`stub`**: Random generated data (for testing)

### For TADAWUL Market:
- **`csv`**: Read from local CSV files
- **`stub`**: Random generated data (for testing)

## Examples

### Example 1: Ingest US Market Data (Stooq Provider)

Ingest real data for Apple (AAPL) and Microsoft (MSFT) from Stooq:

```bash
cargo run --bin trading-cli -- ingest \
  --market US \
  --symbols AAPL,MSFT \
  --start 2023-01-01 \
  --end 2024-12-31 \
  --provider stooq \
  --timeframe 1d
```

**What this does:**
- Fetches daily OHLCV data from Stooq for AAPL and MSFT
- Downloads data from 2023-01-01 to 2024-12-31
- Stores it in the database

**Expected output:**
```
Using Stooq provider for US market
Ingesting data for US:AAPL
Ingesting data for US:MSFT
Ingestion complete: 1044 total rows inserted

Database Summary:
--------------------------------------------------------------------------------
  US:AAPL: 522 candles | 2023-01-03 to 2024-12-31
  US:MSFT: 522 candles | 2023-01-03 to 2024-12-31
--------------------------------------------------------------------------------
```

### Example 2: Ingest TADAWUL Market Data (CSV Provider)

If you have Tadawul CSV files in `./data/tadawul/`:

```bash
cargo run --bin trading-cli -- ingest \
  --market TADAWUL \
  --symbols 2222,1120 \
  --start 2023-01-01 \
  --end 2024-12-31 \
  --provider csv \
  --csv-path ./data/tadawul \
  --timeframe 1d
```

**CSV File Format:**
Your CSV files should be named like `2222.csv`, `1120.csv` and contain:
```csv
Date,Open,High,Low,Close,Volume
2023-01-01,100.5,102.0,99.0,101.0,1000000
2023-01-02,101.0,103.0,100.5,102.5,1200000
...
```

### Example 3: Ingest Test Data (Stub Provider)

For quick testing with generated data:

```bash
# US Market
cargo run --bin trading-cli -- ingest \
  --market US \
  --symbols AAPL,MSFT,GOOGL \
  --start 2023-01-01 \
  --end 2024-12-31 \
  --provider stub

# TADAWUL Market
cargo run --bin trading-cli -- ingest \
  --market TADAWUL \
  --symbols 2222,1120,2010 \
  --start 2023-01-01 \
  --end 2024-12-31 \
  --provider stub
```

## Verify Ingested Data

After ingestion, verify the data was stored correctly:

```bash
cargo run --bin trading-cli -- verify-db \
  --market US \
  --symbols AAPL,MSFT
```

**Expected output:**
```
Verifying database for US market...
  US:AAPL: 522 candles | 2023-01-03 to 2024-12-31
  US:MSFT: 522 candles | 2023-01-03 to 2024-12-31
```

## Common Symbols

### US Market (via Stooq):
- **AAPL** - Apple Inc.
- **MSFT** - Microsoft Corporation
- **GOOGL** - Alphabet Inc.
- **AMZN** - Amazon.com Inc.
- **TSLA** - Tesla Inc.
- **META** - Meta Platforms Inc.
- **NVDA** - NVIDIA Corporation

### TADAWUL Market:
- **2222** - Saudi Aramco
- **1120** - Al Rajhi Bank
- **2010** - Saudi Basic Industries Corporation (SABIC)
- **1010** - Riyad Bank
- **1150** - Bank AlBilad

## Troubleshooting

### Error: "No symbols available for this market"

**Solution:** You need to ingest data first using the CLI command above.

### Error: "Failed to fetch symbols" (Stooq provider)

**Possible causes:**
1. Network connectivity issue
2. Symbol doesn't exist on Stooq
3. Date range is invalid

**Solution:**
- Check your internet connection
- Verify the symbol exists (try a well-known symbol like AAPL)
- Ensure start date is before end date

### Error: "CSV file not found" (TADAWUL CSV provider)

**Solution:**
- Ensure CSV files exist in the specified path
- Check file naming: should be `<symbol>.csv` (e.g., `2222.csv`)
- Verify CSV format matches the expected schema

### Error: Database connection failed

**Solution:**
1. Ensure Docker containers are running:
   ```bash
   docker compose ps
   ```
2. Check `DATABASE_URL` in your `.env` file
3. Verify migrations are applied:
   ```bash
   cargo run --bin trading-cli -- migrate
   ```

## Quick Start: Get Some Data Now

**For US Market (real data):**
```bash
cargo run --bin trading-cli -- ingest \
  --market US \
  --symbols AAPL,MSFT \
  --start 2024-01-01 \
  --end 2024-12-31 \
  --provider stooq
```

**For TADAWUL Market (test data):**
```bash
cargo run --bin trading-cli -- ingest \
  --market TADAWUL \
  --symbols 2222,1120 \
  --start 2024-01-01 \
  --end 2024-12-31 \
  --provider stub
```

After running either command, refresh your browser and the symbols should appear in the "New Backtest" form!

## Next Steps

Once data is ingested:
1. Go to the web UI: `http://localhost:3000/app/backtests/new`
2. Select the market (US or TADAWUL)
3. You should now see the symbols you ingested
4. Select symbols, set dates, and create your backtest!

