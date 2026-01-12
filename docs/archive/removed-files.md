# Removed Files Archive

This document tracks files that were removed or archived during repository cleanup.

**Date:** 2026-01-12

---

## Files Moved to Archive

The following files were moved to `/docs/archive/` because they are:
- Historical status reports
- Past bug fixes (already applied)
- Deprecated implementation notes
- Reference-only documentation

### Status & Assessment Docs
- `COMPLETE_STATUS_SUMMARY.md` → Historical status snapshot
- `COMPLETION_CHECKLIST.md` → Feature completion tracking (outdated)
- `PRODUCTION_READINESS_REPORT.md` → Production readiness assessment (historical)
- `SYSTEM_STATUS.md` → Historical system status
- `TECHNICAL_ASSESSMENT.md` → Technical evaluation (reference)

### Implementation Notes
- `TRADES_EQUITY_IMPLEMENTATION.md` → Feature implementation notes (completed)
- `I18N_IMPLEMENTATION.md` → I18n setup notes (already implemented)
- `I18N_FIX_NOT_FOUND.md` → I18n troubleshooting (resolved)

### Fix Documentation
- `BUILD_FIXES.md` → Historical build issue fixes (already applied)
- `FIXES_APPLIED.md` → Past bug fixes (already applied)

---

## Files Not Removed

The following files were **kept** because they are:
- Actively used in build/runtime
- Required for CI/CD
- Configuration files

### Build & Runtime Files
- `Cargo.toml` / `Cargo.lock` - Rust dependencies
- `package.json` / `pnpm-lock.yaml` - Node.js dependencies
- `docker-compose.yml` - Infrastructure setup
- `justfile` - Development workflow (actively used)
- `Makefile` - Kept for compatibility (though `justfile` is preferred)

### Configuration Files
- All files in `/config/` - Market configurations (runtime)
- All files in `/migrations/` - Database migrations (runtime)
- `apps/web/prisma/schema.prisma` - Database schema (build-time)

### Source Code
- All `.rs`, `.ts`, `.tsx`, `.js` files - Source code (never remove)

---

## Makefile Status

The `Makefile` was **kept** but is considered **deprecated**:
- The project now uses `justfile` for workflow automation
- `justfile` provides more features and better organization
- `Makefile` is kept for backward compatibility
- **Recommendation:** Use `just` commands instead of `make`

---

## Documentation Reorganization

All markdown files were moved from:
- Project root → `/docs/[category]/`
- `apps/web/` → `/docs/frontend/`

This ensures:
- Clean repository root
- Single documentation location
- Better organization
- Easier maintenance

---

## Notes

- No source code files were deleted
- No configuration files were deleted
- No build artifacts were deleted (they're in `.gitignore`)
- All documentation was preserved (moved, not deleted)
- Historical docs moved to archive for reference

