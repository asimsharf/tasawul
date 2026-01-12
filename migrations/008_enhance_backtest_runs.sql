-- Enhance backtest_runs table with missing fields
-- Note: This table may have been created by Prisma with camelCase columns
-- We'll only add columns that don't exist and create indexes safely

-- Add started_at/startedAt if it doesn't exist
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name = 'backtest_runs' 
                   AND column_name IN ('started_at', 'startedAt')) THEN
        BEGIN
            ALTER TABLE backtest_runs ADD COLUMN started_at TIMESTAMPTZ;
        EXCEPTION WHEN duplicate_column THEN
            -- Column already exists, ignore
            NULL;
        END;
    END IF;
END $$;

-- Add exec_config_name if it doesn't exist
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name = 'backtest_runs' 
                   AND column_name IN ('exec_config_name', 'execConfigName')) THEN
        BEGIN
            ALTER TABLE backtest_runs ADD COLUMN exec_config_name TEXT;
        EXCEPTION WHEN duplicate_column THEN
            -- Column already exists, ignore
            NULL;
        END;
    END IF;
END $$;

-- Add index for filtering (market and status should exist in both schemas)
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns 
               WHERE table_name = 'backtest_runs' AND column_name = 'market') THEN
        CREATE INDEX IF NOT EXISTS idx_backtest_runs_market_status ON backtest_runs (market, status);
    END IF;
END $$;

-- Create index on created_at/createdAt (whichever exists)
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns 
               WHERE table_name = 'backtest_runs' AND column_name = 'created_at') THEN
        CREATE INDEX IF NOT EXISTS idx_backtest_runs_created_at_range ON backtest_runs (created_at DESC);
    ELSIF EXISTS (SELECT 1 FROM information_schema.columns 
                  WHERE table_name = 'backtest_runs' AND column_name = 'createdAt') THEN
        CREATE INDEX IF NOT EXISTS idx_backtest_runs_createdAt_range ON backtest_runs ("createdAt" DESC);
    END IF;
END $$;

-- Ensure trades table has proper indexes for run_id queries
CREATE INDEX IF NOT EXISTS idx_trades_run_id ON trades (run_id);
CREATE INDEX IF NOT EXISTS idx_trades_run_id_ts ON trades (run_id, timestamp);

-- Enhance equity_curve table with optional fields (only if table exists)
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'equity_curve') THEN
        ALTER TABLE equity_curve
        ADD COLUMN IF NOT EXISTS cash DECIMAL(20, 8),
        ADD COLUMN IF NOT EXISTS drawdown_pct DECIMAL(10, 4);
    END IF;
END $$;
