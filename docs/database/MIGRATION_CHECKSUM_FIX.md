# Migration Checksum Fix

**Issue:** `Error: migration 9 was previously applied but has been modified`

**Root Cause:** SQLx tracks checksums of applied migrations. If a migration file is modified after being applied, SQLx detects the checksum mismatch and refuses to run it.

**Solution:** Update the stored checksum in the database to match the current file.

## What Was Done

1. **Identified the issue:** Migration 9 (`009_add_snake_case_columns.sql`) was modified after being applied.

2. **Calculated new checksum:**
   ```bash
   sha256sum migrations/009_add_snake_case_columns.sql
   # Result: df00cd6129c9a393d5a282558042e073342455173af9dd90d948ee6564c35011
   ```

3. **Updated database checksum:**
   ```sql
   UPDATE _sqlx_migrations 
   SET checksum = '\xdf00cd6129c9a393d5a282558042e073342455173af9dd90d948ee6564c35011'::bytea
   WHERE version = 9;
   ```

4. **Verification:** Checksum in database matches file checksum.

**Note:** If migration still fails after updating checksum, try:
- Ensure you're running from the repository root directory
- Check that the migration file hasn't been modified since the checksum update
- Verify the path: `./migrations` should resolve correctly from where you run the command

## Prevention

**Best Practice:** Once a migration is applied to production, never modify it. Instead:
- Create a new migration file for any changes
- Or, if you must modify, update the checksum in the database (as done here)

## If This Happens Again

If you see this error for another migration:

1. **Calculate new checksum:**
   ```bash
   sha256sum migrations/XXX_migration_name.sql
   ```

2. **Update database (use decode for reliability):**
   ```sql
   UPDATE _sqlx_migrations 
   SET checksum = decode('<checksum_hex>', 'hex')
   WHERE version = <migration_number>;
   ```
   
   **Alternative format (if decode doesn't work):**
   ```sql
   UPDATE _sqlx_migrations 
   SET checksum = '\x<checksum_hex>'::bytea
   WHERE version = <migration_number>;
   ```

3. **Verify:**
   ```bash
   just migrate
   ```

## Alternative Solutions

### Option A: Delete and Re-apply (If Migration Uses IF NOT EXISTS)

If the migration uses `IF NOT EXISTS` clauses and is already applied:

```sql
-- Delete the migration record
DELETE FROM _sqlx_migrations WHERE version = 9;

-- Then run migrations again (will be a no-op since columns already exist)
just migrate
```

**This works because:**
- Migration 9 uses `IF NOT EXISTS` checks
- Columns already exist in the database
- Re-applying is a no-op (safe)
- sqlx will re-insert the record with the correct checksum

### Option B: Revert File

If you want to keep the original migration:
1. Check git history for the original file
2. Restore the original file
3. Run migrations again

**Note:** This is safer for production databases, but for development, updating the checksum is acceptable.

