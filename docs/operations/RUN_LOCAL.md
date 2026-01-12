# 🚀 Running Tadawul Trading Platform Locally

**Production-grade local development workflow**

This guide provides a streamlined workflow for running the complete trading platform locally using the `just` command runner.

---

## 📋 Prerequisites

1. **Docker & Docker Compose** - For PostgreSQL and Redis
2. **Rust 1.75+** - For backend services
3. **Node.js 18+ & pnpm** - For frontend
4. **just** - Command runner (install: `cargo install just` or `brew install just`)

### Install `just`:

```bash
# macOS
brew install just

# Or via cargo
cargo install just

# Verify installation
just --version
```

---

## ⚡ Quick Start

### 1. **One Command: Start Infrastructure**

```bash
just infra-up
```

This starts:
- PostgreSQL (TimescaleDB) on port **5433**
- Redis on port **6380**

**Verify:**
```bash
just status
```

---

### 2. **One Command: Run Migrations**

```bash
just migrate
```

This runs:
- Rust (sqlx) migrations via `trading-cli`
- Prisma migrations (if `apps/web` exists)

**Note:** First-time Prisma setup may require baselining (see Troubleshooting).

---

### 3. **Start Services (3 Terminals)**

You need **3 separate terminals** for API, Worker, and Frontend:

#### **Terminal 1: API Server**
```bash
just api
```

**Expected output:**
```
🚀 Starting Rust API server...
   API will be available at: http://localhost:3001
   Swagger UI: http://localhost:3001/docs
```

#### **Terminal 2: Worker Service** ⚠️ **CRITICAL**
```bash
just worker
```

**Expected output:**
```
⚙️  Starting worker service...
   Worker will process backtest jobs from Redis queue
   ⚠️  CRITICAL: Worker must be running for backtests to process!
```

**⚠️ IMPORTANT:** Without the worker, backtests will stay in "queued" status forever!

#### **Terminal 3: Frontend**
```bash
just web
```

**Expected output:**
```
🌐 Starting Next.js frontend...
   Frontend will be available at: http://localhost:3000
```

---

### 4. **One Command: Verify Everything**

```bash
just verify
```

This checks:
- ✅ Infrastructure (PostgreSQL, Redis)
- ✅ API health and Swagger UI
- ✅ Database connectivity
- ✅ Redis connectivity
- ✅ Frontend availability

---

## 🔧 Setup Steps (First Time)

### Step 1: Clone and Install Dependencies

```bash
# Install Rust dependencies (automatic on first build)
# Install Next.js dependencies
cd apps/web
pnpm install
cd ../..
```

### Step 2: Configure Environment Variables

#### **Root `.env` (for Rust services):**

```bash
# Copy example
cp .env.example .env

# Edit .env (optional - defaults work for local dev)
# DATABASE_URL=postgresql://postgres:postgres@localhost:5433/trading
# REDIS_URL=redis://127.0.0.1:6380
# RUST_LOG=info
```

#### **Frontend `.env.local` (for Next.js):**

```bash
cd apps/web
cp .env.example .env.local  # If .env.example exists in apps/web/
# Or create manually:
cat > .env.local << 'EOF'
DATABASE_URL=postgresql://postgres:postgres@localhost:5433/trading
REDIS_URL=redis://127.0.0.1:6380
NEXTAUTH_URL=http://localhost:3000
NEXTAUTH_SECRET=dev-secret-change-in-production
ENCRYPTION_KEY=dev-encryption-key-change-in-production-32-bytes
EOF
cd ../..
```

**Generate secure secrets (production):**
```bash
# NEXTAUTH_SECRET
openssl rand -hex 16

# ENCRYPTION_KEY (32-byte base64)
openssl rand -base64 32
```

### Step 3: Start Infrastructure

```bash
just infra-up
```

Wait for services to be healthy (check with `just status`).

### Step 4: Run Migrations

```bash
just migrate
```

**First-time Prisma setup:** If you see `P3005` error (database not empty), baseline the migration:

```bash
cd apps/web
pnpm prisma migrate resolve --applied 20240111000000_add_locale_fields
pnpm prisma generate
cd ../..
```

### Step 5: Ingest Sample Data (Optional but Recommended)

Before creating backtests, you need market data:

```bash
# US Market (Stooq - free, takes 5-10 minutes)
cargo run --bin trading-cli ingest \
  --provider stooq \
  --market US \
  --symbols AAPL MSFT GOOGL \
  --start-date 2020-01-01 \
  --end-date 2024-12-31
```

**Verify data:**
```bash
# Check API is running first
curl http://localhost:3001/health

# List symbols (requires API key)
curl -H "X-API-Key: YOUR_KEY" http://localhost:3001/symbols?market=US
```

### Step 6: Start All Services

```bash
# Terminal 1
just api

# Terminal 2
just worker

# Terminal 3
just web
```

### Step 7: Verify

```bash
just verify
```

---

## 🎯 Available Commands

Run `just` (or `just --list`) to see all available commands:

| Command | Description |
|---------|-------------|
| `just infra-up` | Start PostgreSQL + Redis |
| `just infra-down` | Stop infrastructure |
| `just redis-port` | Show Redis port mapping |
| `just migrate` | Run all migrations (sqlx + prisma) |
| `just build` | Build Rust + Next.js |
| `just api` | Start API server |
| `just worker` | Start worker service |
| `just web` | Start Next.js frontend |
| `just verify` | Verify all services |
| `just status` | Show service status |
| `just clean` | Clean build artifacts |
| `just setup` | Full setup (infra + migrate) |

---

## 🐛 Troubleshooting

### **1. Worker Not Running → Backtests Queued Forever**

**Symptom:** Backtests created via UI stay in "queued" status.

**Cause:** Worker service is not running.

**Solution:**
```bash
# Start worker in a separate terminal
just worker

# Verify worker is processing jobs (check logs for "Processing backtest job")
```

**Prevention:** Always start worker before creating backtests.

---

### **2. Redis Port Confusion**

**Symptom:** Connection errors, wrong port in code.

**Clarification:**
- **External port (use in code):** `6380`
- **Internal port (Docker):** `6379`
- **Connection string:** `redis://127.0.0.1:6380`

**Verify:**
```bash
just redis-port
# Should show: 0.0.0.0:6380

# Test connection
redis-cli -h localhost -p 6380 ping
# Expected: PONG
```

**Fix:** Always use port `6380` in `REDIS_URL` and connection strings.

---

### **3. Missing Data Ingest → No Symbols Available**

**Symptom:** No symbols appear in "New Backtest" form, or API returns empty symbol list.

**Cause:** No market data ingested into database.

**Solution:**
```bash
# Ingest sample data (US market)
cargo run --bin trading-cli ingest \
  --provider stooq \
  --market US \
  --symbols AAPL MSFT \
  --start-date 2020-01-01 \
  --end-date 2024-12-31

# Verify symbols are available
curl -H "X-API-Key: YOUR_KEY" http://localhost:3001/symbols?market=US
```

**Prevention:** Always ingest data before creating backtests.

---

### **4. Prisma Decimal Serialization Warnings**

**Symptom:** Browser console shows warnings about Decimal objects.

**Cause:** Prisma `Decimal` type cannot be serialized to JSON for client components.

**Status:** ✅ **Already Fixed** - All API routes convert `Decimal` to `number`.

**If you see warnings:**
```bash
# Clear Next.js cache and restart
cd apps/web
rm -rf .next
pnpm dev
```

---

### **5. Prisma Migration Error: P3005 (Database Not Empty)**

**Symptom:** `pnpm prisma migrate deploy` fails with "database schema is not empty".

**Cause:** Database was created with Rust `sqlx` migrations, but Prisma has no migration history.

**Solution:**
```bash
cd apps/web
pnpm prisma migrate resolve --applied 20240111000000_add_locale_fields
pnpm prisma generate
cd ../..
```

**Prevention:** Always baseline Prisma migrations if database exists from sqlx migrations.

---

### **6. Module Resolution Errors (ReactQueryDevtools)**

**Symptom:** Build fails with module resolution errors.

**Status:** ✅ **Already Fixed** - Uses dynamic import with `ssr: false`.

**If you see errors:**
```bash
cd apps/web
rm -rf .next node_modules/.cache
pnpm install
pnpm dev
```

---

### **7. Database Connection Failed**

**Symptom:** Services can't connect to PostgreSQL.

**Check:**
```bash
# Verify PostgreSQL is running
just status

# Test connection
psql postgresql://postgres:postgres@localhost:5433/trading -c "SELECT 1;"
```

**Fix:**
```bash
# Restart infrastructure
just infra-down
just infra-up

# Wait for health check
sleep 5
just verify
```

---

### **8. Port Already in Use**

**Symptom:** Services fail to start, port conflicts.

**Check:**
```bash
# Check what's using the port
lsof -i :3001  # API
lsof -i :3000  # Frontend
lsof -i :5433  # PostgreSQL
lsof -i :6380  # Redis
```

**Fix:**
- Stop conflicting services, or
- Modify `docker-compose.yml` to use different ports

---

### **9. API Key Not Working**

**Symptom:** API returns 401 Unauthorized.

**Check:**
```bash
# Verify API key is correct
curl -H "X-API-Key: YOUR_KEY" http://localhost:3001/health

# Create new API key (if needed)
cargo run --bin trading-cli -- create-api-key "test-key"
```

**Note:** In Next.js app, API keys are stored encrypted in `api_credentials` table.

---

### **10. Build Errors**

**Symptom:** `cargo build` or `pnpm build` fails.

**Fix:**
```bash
# Clean and rebuild
just clean
just build

# For Rust-specific issues
cargo clean
cargo build

# For Next.js-specific issues
cd apps/web
rm -rf .next node_modules
pnpm install
pnpm build
```

---

### **11. Migration Checksum Mismatch**

**Symptom:** `Error: migration X was previously applied but has been modified`

**Cause:** A migration file was modified after being applied. SQLx tracks checksums to prevent accidental changes.

**Solution:**

**Option A: Update Checksum (Development)**
```bash
# 1. Calculate new checksum
sha256sum migrations/XXX_migration_name.sql
# Note the hex output

# 2. Update database checksum
psql $DATABASE_URL << SQL
UPDATE _sqlx_migrations 
SET checksum = '\x<checksum_hex>'::bytea
WHERE version = <migration_number>;
SQL

# 3. Verify
just migrate
```

**Option B: Revert File (Safer)**
```bash
# Restore original file from git
git checkout HEAD -- migrations/XXX_migration_name.sql

# Run migrations
just migrate
```

**Prevention:** Once a migration is applied, never modify it. Create a new migration instead.

**See:** `MIGRATION_CHECKSUM_FIX.md` for detailed instructions.

---

## 📊 Service URLs

| Service | URL | Description |
|---------|-----|-------------|
| Frontend | http://localhost:3000 | Next.js app |
| API | http://localhost:3001 | Rust API server |
| Swagger UI | http://localhost:3001/docs | API documentation |
| Health Check | http://localhost:3001/health | API health endpoint |
| PostgreSQL | localhost:5433 | Database |
| Redis | localhost:6380 | Cache & job queue |

---

## 🔄 Typical Workflow

### **Daily Development:**

```bash
# 1. Start infrastructure (if not running)
just infra-up

# 2. Verify everything
just verify

# 3. Start services (3 terminals)
just api      # Terminal 1
just worker   # Terminal 2
just web      # Terminal 3

# 4. Develop and test
# ... make changes ...

# 5. Stop services (Ctrl+C in each terminal)

# 6. Stop infrastructure (optional)
just infra-down
```

### **After Code Changes:**

```bash
# Rebuild if needed
just build

# Restart services
# (Ctrl+C and restart each service)
```

### **After Database Schema Changes:**

```bash
# Run migrations
just migrate

# Restart services
```

---

## 🛑 Stopping Services

### **Stop Services (Ctrl+C):**
- Press `Ctrl+C` in each terminal (API, Worker, Frontend)

### **Stop Infrastructure:**
```bash
just infra-down
```

### **Stop and Remove Data (⚠️ Deletes All Data):**
```bash
docker compose down -v
```

---

## 📝 Environment Variables Reference

### **Root `.env` (Rust Services):**

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL` | PostgreSQL connection string | `postgresql://postgres:postgres@localhost:5433/trading` |
| `REDIS_URL` | Redis connection string | `redis://127.0.0.1:6380` |
| `RUST_LOG` | Logging level | `info` |

### **`apps/web/.env.local` (Next.js):**

| Variable | Description | Required |
|----------|-------------|----------|
| `DATABASE_URL` | PostgreSQL connection string | ✅ Yes |
| `REDIS_URL` | Redis connection string | ✅ Yes |
| `NEXTAUTH_URL` | NextAuth.js base URL | ✅ Yes |
| `NEXTAUTH_SECRET` | NextAuth.js secret | ✅ Yes |
| `ENCRYPTION_KEY` | API key encryption key (32 bytes) | ✅ Yes |

**Generate secrets:**
```bash
# NEXTAUTH_SECRET
openssl rand -hex 16

# ENCRYPTION_KEY
openssl rand -base64 32
```

---

## ✅ Verification Checklist

Before using the application, verify:

- [ ] Infrastructure running (`just status`)
- [ ] Migrations applied (`just migrate`)
- [ ] API server running (`just api`)
- [ ] Worker running (`just worker`) ⚠️ **CRITICAL**
- [ ] Frontend running (`just web`)
- [ ] All services healthy (`just verify`)
- [ ] Market data ingested (if creating backtests)
- [ ] API credential configured in UI

---

## 🎉 Success Indicators

You know everything is working when:

1. ✅ `just verify` shows all green checkmarks
2. ✅ Can access http://localhost:3000 (frontend)
3. ✅ Can access http://localhost:3001/docs (Swagger UI)
4. ✅ Can sign up and create account
5. ✅ Can create backtest
6. ✅ Backtest status changes: queued → running → completed
7. ✅ Can view backtest results (metrics, chart, trades, report)

---

## 📚 Additional Resources

- **API Documentation:** http://localhost:3001/docs (Swagger UI)
- **Complete Status:** See `COMPLETE_STATUS_SUMMARY.md`
- **Quick Start:** See `QUICK_START.md`
- **Production Readiness:** See `PRODUCTION_READINESS_REPORT.md`

---

## 🆘 Getting Help

If you encounter issues not covered here:

1. Check service logs:
   ```bash
   docker compose logs postgres
   docker compose logs redis
   # Check terminal output for API/Worker/Frontend
   ```

2. Verify environment variables:
   ```bash
   # Check .env file exists and has correct values
   cat .env
   ```

3. Check database:
   ```bash
   psql $DATABASE_URL -c "\dt"  # List tables
   ```

4. Check Redis:
   ```bash
   redis-cli -h localhost -p 6380 ping
   ```

---

**Happy Trading! 🚀**
