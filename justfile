# Justfile for Tadawul Trading Platform
# Install just: cargo install just (or brew install just on macOS)

# Default recipe - show available commands
default:
    @just --list

# ============================================================================
# SETUP & INFRASTRUCTURE (Run First)
# ============================================================================

# Start infrastructure (PostgreSQL + Redis) - RUN THIS FIRST
infra-up:
    @echo "🚀 Starting infrastructure services..."
    docker compose up -d postgres redis
    @echo "✅ Infrastructure started"
    @echo "   PostgreSQL: localhost:5433"
    @echo "   Redis: localhost:6380"
    @just redis-port

# Stop infrastructure
infra-down:
    @echo "🛑 Stopping infrastructure services..."
    docker compose down
    @echo "✅ Infrastructure stopped"

# Run all migrations (sqlx + prisma) - RUN AFTER infra-up
migrate:
    @echo "🔄 Running database migrations..."
    @if [ ! -f .env ]; then \
        echo "⚠️  Warning: .env file not found. Using defaults."; \
    fi
    @echo "   Running Rust (sqlx) migrations..."
    @cargo run --bin trading-cli -- migrate || ( \
        echo "⚠️  Migration error detected. If you see 'migration X was previously applied but has been modified',"; \
        echo "   see docs/database/MIGRATION_CHECKSUM_FIX.md for instructions."; \
        exit 1 \
    )
    @if [ -d "apps/web" ]; then \
        echo "   Running Prisma migrations..."; \
        (cd apps/web && pnpm prisma migrate deploy && pnpm prisma generate) || (echo "❌ Prisma migrations failed" && exit 1); \
        echo "✅ Prisma migrations completed"; \
    else \
        echo "   ⏭️  Skipping Prisma (apps/web not found)"; \
    fi
    @echo "✅ All migrations completed"

# Full setup (infra + migrate) - Convenience command
setup:
    @echo "🎯 Full setup: infrastructure + migrations"
    @just infra-up
    @echo ""
    @echo "⏳ Waiting for services to be healthy..."
    @sleep 3
    @just migrate

# ============================================================================
# SERVICES (Start After Setup)
# ============================================================================

# Run API server (loads .env automatically via dotenv) - Terminal 1
api:
    @echo "🚀 Starting Rust API server..."
    @if [ ! -f .env ]; then \
        echo "⚠️  Warning: .env file not found. Using defaults."; \
    fi
    @echo "   API will be available at: http://localhost:3001"
    @echo "   Swagger UI: http://localhost:3001/docs"
    cargo run --bin trading-api

# Run worker service (loads .env automatically via dotenv) - Terminal 2
worker:
    @echo "⚙️  Starting worker service..."
    @if [ ! -f .env ]; then \
        echo "⚠️  Warning: .env file not found. Using defaults."; \
    fi
    @echo "   Worker will process backtest jobs from Redis queue"
    @echo "   ⚠️  CRITICAL: Worker must be running for backtests to process!"
    cargo run --bin trading-worker

# Run Next.js frontend (loads .env.local automatically) - Terminal 3
web:
    @echo "🌐 Starting Next.js frontend..."
    @if [ ! -d "apps/web" ]; then \
        echo "❌ Error: apps/web directory not found"; \
        exit 1; \
    fi
    @if [ ! -f "apps/web/.env.local" ]; then \
        echo "⚠️  Warning: apps/web/.env.local not found."; \
        echo "   Copy .env.example to apps/web/.env.local and configure it."; \
    fi
    @echo "   Frontend will be available at: http://localhost:3000"
    cd apps/web && pnpm dev

# Start all services (for reference - requires 3 terminals)
start-all:
    @echo "🚀 Starting all services..."
    @echo ""
    @echo "⚠️  This requires 3 separate terminals:"
    @echo ""
    @echo "Terminal 1 (API):"
    @echo "   just api"
    @echo ""
    @echo "Terminal 2 (Worker):"
    @echo "   just worker"
    @echo ""
    @echo "Terminal 3 (Frontend):"
    @echo "   just web"
    @echo ""
    @echo "Start infrastructure first:"
    @echo "   just infra-up"
    @echo ""
    @echo "Then verify:"
    @echo "   just verify"

# ============================================================================
# VERIFICATION & STATUS
# ============================================================================

# Verify all services are running and healthy
verify:
    @echo "🔍 Verifying services..."
    @echo ""
    @echo "1️⃣  Infrastructure:"
    @docker compose ps 2>/dev/null | grep -q "postgres.*Up" && echo "   ✅ PostgreSQL running" || echo "   ❌ PostgreSQL not running"
    @docker compose ps 2>/dev/null | grep -q "redis.*Up" && echo "   ✅ Redis running" || echo "   ❌ Redis not running"
    @echo ""
    @echo "2️⃣  API Health:"
    @curl -s http://localhost:3001/health > /dev/null 2>&1 && echo "   ✅ API healthy (http://localhost:3001/health)" || echo "   ❌ API not responding"
    @curl -s http://localhost:3001/docs > /dev/null 2>&1 && echo "   ✅ Swagger UI available (http://localhost:3001/docs)" || echo "   ❌ Swagger UI not available"
    @echo ""
    @echo "3️⃣  Database:"
    @bash -c 'if [ -f .env ]; then source .env 2>/dev/null; psql "$DATABASE_URL" -c "SELECT COUNT(*) FROM backtest_runs;" > /dev/null 2>&1 && echo "   ✅ Database accessible" || echo "   ❌ Database connection failed"; else psql "postgresql://postgres:postgres@localhost:5433/trading" -c "SELECT COUNT(*) FROM backtest_runs;" > /dev/null 2>&1 && echo "   ✅ Database accessible (using default)" || echo "   ❌ Database connection failed"; fi'
    @echo ""
    @echo "4️⃣  Redis:"
    @redis-cli -h localhost -p 6380 ping > /dev/null 2>&1 && echo "   ✅ Redis accessible (localhost:6380)" || echo "   ❌ Redis not accessible"
    @echo ""
    @echo "5️⃣  Frontend:"
    @curl -s http://localhost:3000 > /dev/null 2>&1 && echo "   ✅ Frontend running (http://localhost:3000)" || echo "   ❌ Frontend not running"
    @echo ""
    @echo "📊 Summary: Run 'just verify' after starting all services"

# Show status of all services
status:
    @echo "📊 Service Status:"
    @echo ""
    @docker compose ps
    @echo ""
    @echo "🔗 Service URLs:"
    @echo "   Frontend:  http://localhost:3000"
    @echo "   API:       http://localhost:3001"
    @echo "   Swagger:   http://localhost:3001/docs"
    @echo "   PostgreSQL: localhost:5433"
    @echo "   Redis:     localhost:6380"

# Show Redis port mapping (eliminates confusion)
redis-port:
    @echo "📌 Redis Port Mapping:"
    @docker compose port redis 6379 2>/dev/null || echo "   Redis not running. Start with: just infra-up"

# ============================================================================
# BUILD & CLEAN
# ============================================================================

# Build everything (Rust + Next.js)
build:
    @echo "🔨 Building project..."
    @echo "   Formatting Rust code..."
    cargo fmt
    @echo "   Building Rust binaries..."
    cargo build
    @if [ -d "apps/web" ]; then \
        echo "   Building Next.js app..."; \
        (cd apps/web && pnpm build) || (echo "❌ Next.js build failed" && exit 1); \
        echo "✅ Next.js build completed"; \
    else \
        echo "   ⏭️  Skipping Next.js build (apps/web not found)"; \
    fi
    @echo "✅ Build completed"

# Clean build artifacts
clean:
    @echo "🧹 Cleaning build artifacts..."
    cargo clean
    @if [ -d "apps/web" ]; then \
        echo "   Cleaning Next.js build..."; \
        (cd apps/web && rm -rf .next); \
    fi
    @echo "✅ Clean completed"
