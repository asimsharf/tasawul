# Frontend Setup Guide

## Quick Start

### 1. Install Dependencies

```bash
cd apps/web
pnpm install
```

### 2. Set Up Environment Variables

Create `.env.local` file:

```bash
cd apps/web
cat > .env.local << 'EOF'
DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
NEXTAUTH_URL="http://localhost:3000"
NEXTAUTH_SECRET="dev-secret-change-in-production"
RUST_API_URL="http://localhost:3001"
ENABLE_EMAIL_MAGIC_LINK="false"
ENCRYPTION_KEY="dev-encryption-key-change-in-production-32-bytes"
EOF
```

**For production**, generate secure secrets:
```bash
# Generate NEXTAUTH_SECRET
openssl rand -hex 16

# Generate ENCRYPTION_KEY (32-byte base64)
openssl rand -base64 32
```

### 3. Set Up Database Schema

```bash
cd apps/web
pnpm prisma:generate
pnpm prisma db push
```

### 4. Start Development Server

```bash
cd apps/web
pnpm dev
```

The frontend will be available at: **http://localhost:3000**

## Running the Full Stack

### Terminal 1: Infrastructure
```bash
docker compose up -d
```

### Terminal 2: Rust API
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://127.0.0.1:6380/"
cargo run --bin trading-api
```

### Terminal 3: Rust Worker
```bash
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://127.0.0.1:6380/"
cargo run --bin trading-worker
```

### Terminal 4: Next.js Frontend
```bash
cd apps/web
pnpm dev
```

## Access Points

- **Frontend**: http://localhost:3000
- **Rust API**: http://localhost:3001
- **API Health**: http://localhost:3001/health
- **API Metrics**: http://localhost:3001/metrics

## First-Time Setup

1. Sign up at http://localhost:3000/auth/sign-up
2. Create an organization
3. Add an API credential (stores encrypted API key)
4. Create backtest jobs via the UI

## Troubleshooting

### Prisma Migration Issues
- Use `pnpm prisma db push` for initial setup (non-interactive)
- Use `pnpm prisma:migrate` for creating new migrations (interactive)

### Database Connection
- Ensure PostgreSQL is running: `docker compose ps`
- Check DATABASE_URL matches your setup

### Rust API Connection
- Ensure Rust API is running on port 3001
- Check RUST_API_URL in `.env.local`

