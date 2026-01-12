# 🚀 Quick Start - See It In Action

**Time to First Backtest:** ~15 minutes

---

## ⚡ **5-Minute Setup**

### **1. Start Infrastructure**
```bash
cd /Users/asimsharf/Desktop/Tadawul
docker compose up -d postgres redis
```

### **2. Run Migrations**
```bash
cd apps/web
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
pnpm prisma migrate deploy
pnpm prisma generate
```

### **3. Start Services (3 Terminals)**

**Terminal 1: API Server**
```bash
cd /Users/asimsharf/Desktop/Tadawul
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://localhost:6380"
cargo run --bin trading-api
```

**Terminal 2: Worker** ⚠️ **REQUIRED**
```bash
cd /Users/asimsharf/Desktop/Tadawul
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export REDIS_URL="redis://localhost:6380"
cargo run --bin trading-worker
```

**Terminal 3: Frontend**
```bash
cd /Users/asimsharf/Desktop/Tadawul/apps/web
export DATABASE_URL="postgresql://postgres:postgres@localhost:5433/trading"
export ENCRYPTION_KEY="your-32-byte-key-here"
pnpm dev
```

### **4. Access Application**
Open: `http://localhost:3000`

---

## 📋 **First-Time Setup Checklist**

- [ ] Infrastructure running (PostgreSQL + Redis)
- [ ] Migrations applied
- [ ] API server running (port 3001)
- [ ] Worker running (check logs)
- [ ] Frontend running (port 3000)
- [ ] Market data ingested (see below)
- [ ] Account created
- [ ] API credential configured

---

## 📊 **Ingest Sample Data**

**Before creating backtests, you need market data:**

```bash
# US Market (Stooq - free)
cargo run --bin trading-cli ingest \
  --provider stooq \
  --market US \
  --symbols AAPL MSFT GOOGL \
  --start-date 2020-01-01 \
  --end-date 2024-12-31

# This takes 5-10 minutes depending on symbols
```

**Verify data:**
```bash
# Check symbols are available
curl -H "X-API-Key: YOUR_KEY" http://localhost:3001/symbols?market=US
```

---

## 🎯 **Create Your First Backtest**

1. **Sign Up** at `http://localhost:3000`
2. **Add API Credential:**
   - Organizations → Settings
   - Base URL: `http://localhost:3001`
   - API Key: (generate or use test key)
3. **Create Backtest:**
   - New Backtest → Fill form → Create
4. **Watch It Process:**
   - Status: Queued → Running → Completed
   - Check worker terminal for logs
5. **View Results:**
   - Click on completed backtest
   - Explore all 4 tabs!

---

## ✅ **What's Working**

- ✅ User auth & management
- ✅ Backtest creation
- ✅ Backtest processing (with worker)
- ✅ Results viewing (metrics, chart, trades, report)
- ✅ Comparison
- ✅ i18n (Arabic/English)
- ✅ All recent bugs fixed

---

## ⚠️ **Common Issues**

**Backtests stuck in "Queued"?**
→ Worker service not running (Terminal 2)

**No symbols available?**
→ Ingest market data first

**Decimal warnings?**
→ Restart dev server after fixes

**Module errors?**
→ Clear `.next`: `rm -rf apps/web/.next`

---

**See `COMPLETE_STATUS_SUMMARY.md` for full details!**

