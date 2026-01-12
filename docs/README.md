# Tadawul Trading Platform - Documentation

**📚 All documentation for the Tadawul Trading Platform**

This is the single source of truth for all project documentation. All documentation lives under `/docs` to maintain a clean repository structure.

---

## 🚀 Quick Start

**New to the project?** Start here:

1. **[Local Development Guide](operations/RUN_LOCAL.md)** - Get up and running locally
2. **[Quick Start](operations/QUICK_START.md)** - Fastest path to first backtest
3. **[Architecture Overview](architecture/ARCHITECTURE.md)** - Understand the system design

---

## 📖 Documentation Index

### **Architecture & Design**

- **[Architecture Overview](architecture/ARCHITECTURE.md)** - System architecture, components, and design decisions
- **[File Tree](architecture/FILE_TREE.md)** - Repository structure

### **Backend (Rust API)**

- **[API Documentation](backend/API_DOCUMENTATION.md)** - Complete API reference
- **[API Endpoints](backend/API_ENDPOINTS.md)** - Detailed endpoint documentation
- **[OpenAPI/Swagger Implementation](backend/OPENAPI_IMPLEMENTATION.md)** - OpenAPI setup and usage
- **[Swagger Access](backend/SWAGGER_ACCESS.md)** - How to access Swagger UI

### **Frontend (Next.js)**

- **[Frontend Setup](frontend/README.md)** - Next.js app setup and development
- **[Frontend Setup Guide](frontend/FRONTEND_SETUP.md)** - Detailed setup instructions
- **[I18n Implementation](frontend/I18N_IMPLEMENTATION.md)** - Internationalization setup
- **[Frontend Fixes](frontend/)** - Various frontend fixes and improvements

### **Operations & Development**

- **[Run Locally](operations/RUN_LOCAL.md)** - Complete local development workflow ⭐ **START HERE**
- **[Quick Start](operations/QUICK_START.md)** - Fast setup guide
- **[Start Services](operations/START_SERVICES.md)** - Service startup guide
- **[Setup Guide](operations/SETUP.md)** - Initial setup instructions
- **[API Credentials Setup](operations/SETUP_API_CREDENTIALS.md)** - Configure API access
- **[Workflow Setup](operations/WORKFLOW_SETUP.md)** - Development workflow

### **Database**

- **[Data Ingestion Guide](database/DATA_INGESTION_GUIDE.md)** - How to ingest market data
- **[Migration Checksum Fix](database/MIGRATION_CHECKSUM_FIX.md)** - Troubleshooting migration issues
- **[Prisma Baseline Fix](database/PRISMA_BASELINE_FIX.md)** - Prisma migration setup
- **[Prisma Schema Fixes](database/PRISMA_SCHEMA_FIXES.md)** - Schema synchronization

### **Archive**

Historical, deprecated, or reference-only documentation:

- **[Build Fixes](archive/BUILD_FIXES.md)** - Historical build issue fixes
- **[Fixes Applied](archive/FIXES_APPLIED.md)** - Past bug fixes
- **[Complete Status Summary](archive/COMPLETE_STATUS_SUMMARY.md)** - Project status snapshot
- **[Completion Checklist](archive/COMPLETION_CHECKLIST.md)** - Feature completion tracking
- **[Production Readiness Report](archive/PRODUCTION_READINESS_REPORT.md)** - Production readiness assessment
- **[System Status](archive/SYSTEM_STATUS.md)** - Historical system status
- **[Technical Assessment](archive/TECHNICAL_ASSESSMENT.md)** - Technical evaluation
- **[Trades & Equity Implementation](archive/TRADES_EQUITY_IMPLEMENTATION.md)** - Feature implementation notes
- **[I18n Fixes](archive/I18N_FIX_NOT_FOUND.md)** - I18n troubleshooting
- **[I18n Implementation](archive/I18N_IMPLEMENTATION.md)** - I18n setup notes

---

## 🏗️ Project Structure

```
Tadawul/
├── apps/
│   └── web/              # Next.js frontend application
├── crates/
│   ├── api/              # Rust API server
│   ├── worker/           # Background job processor
│   ├── cli/               # Command-line tools
│   ├── core/              # Core domain types
│   ├── data/              # Data providers
│   ├── execution/         # Execution simulation
│   ├── backtest/          # Backtesting engine
│   ├── strategies/        # Trading strategies
│   ├── risk/              # Risk management
│   ├── shared/            # Shared utilities
│   └── i18n/              # Internationalization
├── migrations/            # Database migrations
├── config/                # Market configuration files
├── docs/                  # 📚 All documentation (this directory)
├── docker-compose.yml     # Infrastructure setup
├── justfile               # Development workflow commands
└── Cargo.toml             # Rust workspace configuration
```

---

## 🛠️ Development Workflow

### **Using `just` Commands**

The project uses [`just`](https://github.com/casey/just) for workflow automation:

```bash
# Install just (if not installed)
brew install just  # macOS
# or: cargo install just

# See all available commands
just

# Start infrastructure
just infra-up

# Run migrations
just migrate

# Start services (3 terminals)
just api      # Terminal 1
just worker   # Terminal 2
just web      # Terminal 3

# Verify everything
just verify
```

See **[Run Locally](operations/RUN_LOCAL.md)** for complete workflow.

---

## 📝 Documentation Standards

### **Where Documentation Goes**

**All documentation MUST live under `/docs`.**

- ✅ **DO:** Create docs in `/docs/[category]/`
- ❌ **DON'T:** Create markdown files in project root
- ❌ **DON'T:** Create markdown files in `apps/` or `crates/`

### **Documentation Categories**

- **`architecture/`** - System design, architecture decisions
- **`backend/`** - Rust API, backend services
- **`frontend/`** - Next.js app, UI components
- **`operations/`** - Setup, deployment, operations
- **`database/`** - Database schema, migrations, data
- **`ci/`** - CI/CD pipelines, automation
- **`archive/`** - Historical, deprecated docs

### **Naming Convention**

- Use `SCREAMING_SNAKE_CASE.md` for specific guides
- Use `README.md` for category indexes
- Use descriptive names: `RUN_LOCAL.md`, `API_DOCUMENTATION.md`

---

## 🔗 External Resources

- **Rust API Swagger UI:** http://localhost:3001/docs (when running)
- **Frontend App:** http://localhost:3000 (when running)
- **Project Repository:** (add your repo URL)

---

## 📚 Contributing

When adding new documentation:

1. **Choose the right category** under `/docs`
2. **Follow naming conventions** (SCREAMING_SNAKE_CASE.md)
3. **Update this README** with a link to your new doc
4. **Use relative links** to other docs (e.g., `[Link](operations/RUN_LOCAL.md)`)
5. **Keep it focused** - one doc per topic

---

## 🆘 Getting Help

- **Setup Issues?** → [Run Locally](operations/RUN_LOCAL.md)
- **API Questions?** → [API Documentation](backend/API_DOCUMENTATION.md)
- **Frontend Issues?** → [Frontend Setup](frontend/README.md)
- **Database Problems?** → [Database Docs](database/)

---

## 📄 License

MIT OR Apache-2.0

---

**Last Updated:** 2026-01-12

