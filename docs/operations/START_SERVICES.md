# 🚀 Starting All Services - Step-by-Step Guide

This guide shows you how to start all services (backend and frontend) from scratch.

## Prerequisites

- Docker and Docker Compose installed
- Rust 1.75+ installed
- Node.js 18+ and pnpm installed (for frontend)

## Step-by-Step Startup

### Step 1: Start Docker Services (PostgreSQL & Redis)

Open **Terminal 1** and run:

```bash
cd /Users/asimsharf/Desktop/Tadawul
docker compose up -d
```

**Verify services are running:**
```bash
docker compose ps
```

You should see `postgres` and `redis` containers running.

**Expected output:**
```
NAME                STATUS          PORTS
trading-postgres    Up (healthy)    0.0.0.0:5433->5432/tcp
trading-redis       Up (healthy)    0.0.0.0:6380->6379/tcp
```

---

### Step 2: Configure Environment Variables

Create a `.env` file in the project root (if it doesn't exist):

```bash
cd /Users/asimsharf/Desktop/Tadawul
cat > .env << 'EOF'
# Database Configuration
DATABASE_URL=postgresql://postgres:postgres@localhost:5433/trading

# Redis Configuration
REDIS_URL=redis://127.0.0.1:6380

# Logging
RUST_LOG=info
EOF
```

**Note:** All Rust binaries (API, Worker, CLI) will automatically load variables from `.env` file. You don't need to export them manually anymore!

---

### Step 3: Run Database Migrations

Still in **Terminal 1**, run migrations:

```bash
cargo run --bin trading-cli -- migrate
```

**Expected output:**
```
Running migrations...
Migration 001_initial_schema.sql applied
Migration 002_create_candles.sql applied
...
Migration completed successfully
```

---

### Step 4: Start Rust API Server

Open **Terminal 2** and run:

```bash
cd /Users/asimsharf/Desktop/Tadawul

# Environment variables are loaded from .env automatically
# Start the API server
cargo run --bin trading-api
```

**Expected output:**
```
Starting trading API server...
Listening on http://0.0.0.0:3001
```

**Verify API is running:**
```bash
curl http://localhost:3001/health
```

Should return: `OK`

---

### Step 5: Start Rust Worker (Background Job Processor)

Open **Terminal 3** and run:

```bash
cd /Users/asimsharf/Desktop/Tadawul

# Environment variables are loaded from .env automatically
# Start the worker
cargo run --bin trading-worker
```

**Expected output:**
```
Starting trading worker...
Polling Redis queue for jobs...
```

The worker will continuously poll Redis for backtest jobs.

---

### Step 6: Start Next.js Frontend

Open **Terminal 4** and run:

```bash
cd /Users/asimsharf/Desktop/Tadawul/apps/web

# Set environment variables (create .env.local if it doesn't exist)
export NEXTAUTH_URL="http://localhost:3000"
export NEXTAUTH_SECRET="dev-secret-change-in-production-please-use-random-value"
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"

# Or use existing .env.local file
# Make sure .env.local contains:
# NEXTAUTH_URL="http://localhost:3000"
# NEXTAUTH_SECRET="dev-secret-change-in-production-please-use-random-value"
# DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"

# Start the frontend
pnpm dev
```

**Expected output:**
```
▲ Next.js 14.2.35
- Local:        http://localhost:3000
- Environments: .env.local

✓ Ready in 2.3s
```

**Note:** If port 3000 is in use, Next.js will automatically try 3001, 3002, etc. Update `NEXTAUTH_URL` accordingly.

---

## Quick Reference: All Commands in One Place

### Terminal 1: Docker Services
```bash
cd /Users/asimsharf/Desktop/Tadawul
docker compose up -d
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://127.0.0.1:6380"
cargo run --bin trading-cli -- migrate
```

### Terminal 2: Rust API Server
```bash
cd /Users/asimsharf/Desktop/Tadawul
# Environment variables are loaded from .env automatically
cargo run --bin trading-api
```

### Terminal 3: Rust Worker
```bash
cd /Users/asimsharf/Desktop/Tadawul
# Environment variables are loaded from .env automatically
cargo run --bin trading-worker
```

### Terminal 4: Next.js Frontend
```bash
cd /Users/asimsharf/Desktop/Tadawul/apps/web
pnpm dev
```

---

## Verifying All Services Are Running

### 1. Check Docker Services
```bash
docker compose ps
```

### 2. Check API Health
```bash
curl http://localhost:3001/health
```

### 3. Check API Metrics
```bash
curl http://localhost:3001/metrics
```

### 4. Check Frontend
Open browser: `http://localhost:3000` (or the port shown in Terminal 4)

### 5. Check Worker Logs
Look at Terminal 3 - you should see polling messages.

---

## Stopping Services

### Stop Frontend (Terminal 4)
Press `Ctrl+C`

### Stop Worker (Terminal 3)
Press `Ctrl+C`

### Stop API Server (Terminal 2)
Press `Ctrl+C`

### Stop Docker Services (Terminal 1)
```bash
docker compose down
```

**To stop and remove volumes (⚠️ deletes data):**
```bash
docker compose down -v
```

---

## Restarting Services

### Quick Restart (without stopping Docker)

1. **Restart API Server (Terminal 2):**
   - Press `Ctrl+C` to stop
   - Run `cargo run --bin trading-api` again

2. **Restart Worker (Terminal 3):**
   - Press `Ctrl+C` to stop
   - Run `cargo run --bin trading-worker` again

3. **Restart Frontend (Terminal 4):**
   - Press `Ctrl+C` to stop
   - Run `pnpm dev` again

### Full Restart (including Docker)

1. Stop all services (Ctrl+C in all terminals)
2. Stop Docker: `docker compose down`
3. Start Docker: `docker compose up -d`
4. Run migrations: `cargo run --bin trading-cli -- migrate`
5. Start all services again (follow steps 4-6 above)

---

## Troubleshooting

### Port Already in Use

**API Server (port 3001):**
```bash
lsof -ti:3001 | xargs kill -9
```

**Frontend (port 3000):**
```bash
lsof -ti:3000 | xargs kill -9
```

### Database Connection Error

1. Check Docker is running: `docker compose ps`
2. Verify DATABASE_URL: `echo $DATABASE_URL`
3. Test connection: `psql $DATABASE_URL -c "SELECT 1;"`

### Redis Connection Error

1. Check Redis is running: `docker compose ps | grep redis`
2. Verify REDIS_URL: `echo $REDIS_URL`
3. Test connection: `redis-cli -h 127.0.0.1 -p 6380 ping`

### Frontend Shows 404 Errors

1. Check which port Next.js is using (look at Terminal 4 output)
2. Update `NEXTAUTH_URL` in `.env.local` to match the port
3. Restart the frontend: `pnpm dev`

### Worker Not Processing Jobs

1. Check worker logs in Terminal 3
2. Verify Redis connection: `redis-cli -h 127.0.0.1 -p 6380 ping`
3. Check DATABASE_URL is set correctly

---

## Creating an API Key (for Testing)

After all services are running, create an API key:

```bash
cd /Users/asimsharf/Desktop/Tadawul
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
cargo run --bin trading-cli -- create-api-key --label "dev"
```

**Save the API key** - you'll need it to make authenticated requests.

**Test authenticated endpoint:**
```bash
curl -H "X-API-Key: <your-api-key>" http://localhost:3001/symbols?market=US
```

---

## Summary

**Services and Ports:**
- PostgreSQL: `localhost:5433`
- Redis: `localhost:6380`
- Rust API: `http://localhost:3001`
- Next.js Frontend: `http://localhost:3000` (or next available port)

**Environment Variables (stored in `.env` file):**
- `DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"`
- `REDIS_URL="redis://127.0.0.1:6380"`
- `RUST_LOG=info` (optional, for logging)

All Rust binaries automatically load these from `.env` file - no need to export manually!

**Terminal Layout:**
- Terminal 1: Docker + Migrations
- Terminal 2: Rust API Server
- Terminal 3: Rust Worker
- Terminal 4: Next.js Frontend

---

## Quick Start Script (Optional)

You can create a helper script to start everything. Create `start-all.sh`:

```bash
#!/bin/bash

# Start Docker
echo "Starting Docker services..."
docker compose up -d

# Wait for services to be ready
sleep 5

# Set environment variables
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://127.0.0.1:6380"
export RUST_LOG=info

# Run migrations
echo "Running migrations..."
cargo run --bin trading-cli -- migrate

echo ""
echo "✅ Docker services started!"
echo ""
echo "Now start services in separate terminals:"
echo "  Terminal 2: cargo run --bin trading-api"
echo "  Terminal 3: cargo run --bin trading-worker"
echo "  Terminal 4: cd apps/web && pnpm dev"
```

Make it executable:
```bash
chmod +x start-all.sh
```

Run it:
```bash
./start-all.sh
```

