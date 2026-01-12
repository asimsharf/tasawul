# Run Database Migration for Locale Fields

The i18n implementation requires `locale` fields in the `users` and `organizations` tables.

## Quick Fix (Run SQL directly)

Run this SQL in your database:

```sql
ALTER TABLE "users" ADD COLUMN IF NOT EXISTS "locale" TEXT NOT NULL DEFAULT 'ar';
ALTER TABLE "organizations" ADD COLUMN IF NOT EXISTS "locale" TEXT;
```

### Using psql:

```bash
cd apps/web
psql $DATABASE_URL -f prisma/add_locale_fields.sql
```

Or manually:

```bash
psql postgresql://postgres:postgres@localhost:5433/trading -c "ALTER TABLE users ADD COLUMN IF NOT EXISTS locale TEXT NOT NULL DEFAULT 'ar';"
psql postgresql://postgres:postgres@localhost:5433/trading -c "ALTER TABLE organizations ADD COLUMN IF NOT EXISTS locale TEXT;"
```

### Using Prisma Studio:

1. Open Prisma Studio: `pnpm prisma studio`
2. Go to the SQL tab
3. Paste and run the SQL above

## After Running Migration

1. Regenerate Prisma client:
   ```bash
   pnpm prisma generate
   ```

2. Restart the Next.js dev server

The app will now work correctly with locale support!

