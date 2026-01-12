-- Add run_id column to trades table to link trades to backtest runs
-- Note: backtest_runs.id may be TEXT (from Prisma) or UUID (from Rust migrations)
-- We'll add the column with the matching type
DO $$
DECLARE
    id_type TEXT;
BEGIN
    -- Check what type the backtest_runs.id column is
    SELECT data_type INTO id_type
    FROM information_schema.columns
    WHERE table_name = 'backtest_runs' AND column_name = 'id';
    
    -- Add run_id column only if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns 
                   WHERE table_name = 'trades' AND column_name = 'run_id') THEN
        IF id_type = 'text' THEN
            -- Prisma uses TEXT for IDs
            ALTER TABLE trades ADD COLUMN run_id TEXT REFERENCES backtest_runs(id) ON DELETE CASCADE;
        ELSE
            -- Rust migrations use UUID
            ALTER TABLE trades ADD COLUMN run_id UUID REFERENCES backtest_runs(id) ON DELETE CASCADE;
        END IF;
        
        CREATE INDEX IF NOT EXISTS idx_trades_run_id ON trades (run_id);
    END IF;
END $$;

-- Add attempts count to backtest_runs for tracking retries
ALTER TABLE backtest_runs
ADD COLUMN IF NOT EXISTS attempts INTEGER DEFAULT 0;

