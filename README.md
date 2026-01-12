# Multi-Market Trading Platform

A high-performance, multi-market trading platform built in Rust with support for US and Saudi Tadawul equity markets.

## ⚠️ RISK WARNING

**THIS SOFTWARE IS PROVIDED FOR EDUCATIONAL AND RESEARCH PURPOSES ONLY.**

- **NO GUARANTEE OF PROFIT**: Trading involves substantial risk of loss. Past performance does not guarantee future results.
- **USE AT YOUR OWN RISK**: This platform is not financial advice. Always consult with qualified financial professionals.
- **NO LIABILITY**: The authors and contributors assume no liability for any losses incurred from using this software.

---

## 📚 Documentation

**All documentation has been moved to [`/docs`](docs/README.md).**

👉 **[Start here: Documentation Index](docs/README.md)**

Quick links:
- **[Local Development](docs/operations/RUN_LOCAL.md)** - Get started locally
- **[Quick Start](docs/operations/QUICK_START.md)** - Fast setup
- **[Architecture](docs/architecture/ARCHITECTURE.md)** - System design

---

## Quick Start

### 1. Install Prerequisites

- Rust 1.75+
- Docker & Docker Compose
- Node.js 18+ & pnpm
- `just` command runner (`brew install just` or `cargo install just`)

### 2. Start Infrastructure

```bash
just infra-up
```

### 3. Run Migrations

```bash
just migrate
```

### 4. Start Services

```bash
# Terminal 1: API
just api

# Terminal 2: Worker
just worker

# Terminal 3: Frontend
just web
```

### 5. Access Application

- **Frontend:** http://localhost:3000
- **API:** http://localhost:3001
- **Swagger UI:** http://localhost:3001/docs

---

## Features

- **Multi-Market Support**: US and Saudi Tadawul markets
- **Event-Driven Backtesting**: Realistic simulation with slippage, fees, and spread modeling
- **Realistic Execution Simulation**: Session-aware trading, gap handling, price limits
- **Risk Management**: Position sizing, stop-loss, take-profit, drawdown guards
- **Modular Architecture**: Plugin-like providers for data and execution
- **No Look-Ahead Bias**: Strict chronological processing prevents data leakage
- **Comprehensive Metrics**: CAGR, Sharpe, Sortino, Max Drawdown, Win Rate, Profit Factor
- **Real Market Data**: Stooq.com integration (US), CSV import (Tadawul)
- **Timezone-Aware**: Proper DST handling for US market, correct weekend detection

---

## Project Structure

```
.
├── apps/web/          # Next.js frontend
├── crates/            # Rust workspace crates
│   ├── api/          # API server
│   ├── worker/       # Job processor
│   ├── cli/          # CLI tools
│   └── ...           # Core libraries
├── migrations/       # Database migrations
├── config/           # Market configurations
├── docs/             # 📚 All documentation
└── docker-compose.yml # Infrastructure
```

---

## Development

See **[Documentation](docs/README.md)** for:
- Complete setup instructions
- Architecture details
- API documentation
- Development workflow
- Troubleshooting

---

## License

MIT OR Apache-2.0

---

## Contributing

Contributions are welcome! Please ensure:
- All tests pass
- Code follows Rust conventions
- Risk warnings are maintained
- No look-ahead bias is introduced
- Documentation is updated in `/docs`

---

## Disclaimer

This software is for educational purposes only. Trading involves risk. Always use proper risk management and consult with financial professionals before making trading decisions.
