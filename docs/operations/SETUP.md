# Setup Instructions

## Quick Setup (First Time)

Run these commands in order:

```bash
# 1. Start infrastructure
docker compose up -d

# 2. Set environment variables
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://127.0.0.1:6380/"
export RUST_LOG="info"

# 3. Run migrations (creates all tables including api_keys)
# Option A: Using psql (recommended for first-time setup)
for file in migrations/*.sql; do
  echo "Running $file..."
  docker compose exec -T postgres psql -U postgres -d trading < "$file"
done

# Option B: Using CLI (after migrations are run once)
# cargo run --bin trading-cli -- migrate

# 4. Prepare SQLx offline data (requires sqlx-cli: cargo install sqlx-cli)
cargo sqlx prepare --workspace --database-url "$DATABASE_URL"

# 5. Build the project
cargo build
```

## Subsequent Builds

After the initial setup, you can build without a database connection:

```bash
cargo build
```

SQLx will automatically use the cached query metadata from `.sqlx/` directory.

## Troubleshooting

### If `api_keys` table doesn't exist during build:

Run migrations first:
```bash
for file in migrations/*.sql; do
  docker compose exec -T postgres psql -U postgres -d trading < "$file"
done
```

### If `cargo sqlx prepare` fails:

1. Ensure database is running: `docker compose ps`
2. Ensure migrations are applied: Check with `docker compose exec postgres psql -U postgres -d trading -c "\dt"`
3. Install sqlx-cli: `cargo install sqlx-cli`

