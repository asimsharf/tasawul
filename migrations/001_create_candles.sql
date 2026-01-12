-- Enable TimescaleDB extension
CREATE EXTENSION IF NOT EXISTS timescaledb;

-- Create candles table
CREATE TABLE IF NOT EXISTS candles (
    symbol VARCHAR(50) NOT NULL,
    market VARCHAR(20) NOT NULL,
    timeframe VARCHAR(10) NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL,
    open DECIMAL(20, 8) NOT NULL,
    high DECIMAL(20, 8) NOT NULL,
    low DECIMAL(20, 8) NOT NULL,
    close DECIMAL(20, 8) NOT NULL,
    volume DECIMAL(20, 8) NOT NULL,
    PRIMARY KEY (symbol, market, timeframe, timestamp)
);

-- Convert to hypertable for TimescaleDB
SELECT create_hypertable('candles', 'timestamp', if_not_exists => TRUE);

-- Create indexes
CREATE INDEX IF NOT EXISTS idx_candles_symbol_timestamp ON candles (symbol, market, timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_candles_market_timestamp ON candles (market, timestamp DESC);

