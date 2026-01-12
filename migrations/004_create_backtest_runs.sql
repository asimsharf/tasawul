-- Create backtest_runs table only if it doesn't exist
-- Note: This table may already exist from Prisma migrations with different column names
-- We'll skip table creation if it already exists
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'backtest_runs') THEN
        CREATE TABLE backtest_runs (
            id UUID PRIMARY KEY,
            market VARCHAR(20) NOT NULL,
            strategy VARCHAR(50) NOT NULL,
            symbols TEXT[] NOT NULL,
            start_date TIMESTAMPTZ NOT NULL,
            end_date TIMESTAMPTZ NOT NULL,
            initial_capital DECIMAL(20, 8) NOT NULL,
            final_equity DECIMAL(20, 8),
            status VARCHAR(20) NOT NULL,
            metrics JSONB,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            completed_at TIMESTAMPTZ
        );
        
        -- Create indexes only if we just created the table
        CREATE INDEX IF NOT EXISTS idx_backtest_runs_status ON backtest_runs (status);
        CREATE INDEX IF NOT EXISTS idx_backtest_runs_created_at ON backtest_runs (created_at DESC);
    END IF;
END $$;
