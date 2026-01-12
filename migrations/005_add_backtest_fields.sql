-- Add missing fields to backtest_runs table
ALTER TABLE backtest_runs
ADD COLUMN IF NOT EXISTS request_payload JSONB,
ADD COLUMN IF NOT EXISTS error_message TEXT;

-- Create equity_curve table
-- Note: backtest_runs.id may be TEXT (from Prisma) or UUID (from Rust migrations)
-- We'll create the table with TEXT to match Prisma schema, or UUID if that's what exists
DO $$
DECLARE
    id_type TEXT;
BEGIN
    -- Check what type the backtest_runs.id column is
    SELECT data_type INTO id_type
    FROM information_schema.columns
    WHERE table_name = 'backtest_runs' AND column_name = 'id';
    
    -- Only create equity_curve if it doesn't exist
    IF NOT EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'equity_curve') THEN
        IF id_type = 'text' THEN
            -- Prisma uses TEXT for IDs
            CREATE TABLE equity_curve (
                run_id TEXT NOT NULL REFERENCES backtest_runs(id) ON DELETE CASCADE,
                timestamp TIMESTAMPTZ NOT NULL,
                equity DECIMAL(20, 8) NOT NULL,
                PRIMARY KEY (run_id, timestamp)
            );
        ELSE
            -- Rust migrations use UUID
            CREATE TABLE equity_curve (
                run_id UUID NOT NULL REFERENCES backtest_runs(id) ON DELETE CASCADE,
                timestamp TIMESTAMPTZ NOT NULL,
                equity DECIMAL(20, 8) NOT NULL,
                PRIMARY KEY (run_id, timestamp)
            );
        END IF;
        
        CREATE INDEX IF NOT EXISTS idx_equity_curve_run_id ON equity_curve (run_id);
        CREATE INDEX IF NOT EXISTS idx_equity_curve_timestamp ON equity_curve (run_id, timestamp ASC);
    END IF;
END $$;

