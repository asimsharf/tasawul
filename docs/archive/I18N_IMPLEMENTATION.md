# Internationalization (i18n) Implementation Guide

## Overview

This document describes the production-grade internationalization (Arabic default + English) and error handling implementation across the entire trading platform.

## ✅ Completed Components

### 1. Shared i18n Package
- **Location**: `/packages/i18n/`
- **Files**: `ar.json`, `en.json`
- **Status**: ✅ Complete with 50+ translation keys covering:
  - Authentication errors
  - Validation messages
  - Backtest operations
  - System errors
  - Market and symbol errors

### 2. Backend (Rust) - Core Infrastructure

#### i18n Crate (`crates/i18n/`)
- ✅ `Language` enum (Arabic/English) with RTL detection
- ✅ `I18n` struct with embedded translations
- ✅ Fallback logic: Arabic → English → key
- ✅ Tests for translation functionality

#### Error Handling (`crates/api/src/error.rs`)
- ✅ `ErrorCode` enum with stable codes (50+ variants)
- ✅ `ApiError` enum with HTTP status mapping
- ✅ `ErrorResponse` schema with:
  - Stable error codes
  - Localized messages
  - Optional details (non-sensitive)
  - Request ID
  - Timestamp

#### Middleware (`crates/api/src/error.rs`)
- ✅ Language extraction middleware:
  - Priority: `X-Lang` header → `Accept-Language` → query param → Arabic default
- ✅ Request ID middleware (enhanced to store in extensions)
- ✅ I18n instance stored in request extensions

#### Integration Points
- ✅ Language middleware added to router
- ✅ Error helpers module created
- ⚠️ **TODO**: Update handlers to use new error system (see below)

### 3. Frontend (Next.js) - Core Infrastructure

#### next-intl Setup
- ✅ Package installed
- ✅ Configuration file: `src/i18n/request.ts`
  - Reads from cookie → user DB preference → Arabic default
- ✅ Middleware: `src/middleware.ts`
  - Supports `ar` and `en`
  - Default: Arabic
  - No URL prefix (uses cookies/DB)

#### Translation Files
- ✅ `messages/ar.json` - Arabic translations
- ✅ `messages/en.json` - English translations
- ✅ Covers common UI elements, auth, validation, backtests

#### Root Layout
- ✅ Updated to support RTL/LTR
- ✅ `dir` attribute set based on locale
- ✅ `lang` attribute set correctly
- ✅ NextIntlClientProvider integrated

#### Language Switcher Component
- ✅ `src/components/language-switcher.tsx`
- ✅ Updates cookie and user DB preference
- ⚠️ **Note**: Requires dropdown-menu component (see fixes below)

#### API Route
- ✅ `src/app/api/user/locale/route.ts`
- ✅ Updates user locale in database

### 4. Database Schema
- ✅ User model: Added `locale` field (default: "ar")
- ✅ Organization model: Added optional `locale` field
- ⚠️ **TODO**: Run Prisma migration

## ⚠️ Remaining Tasks

### Backend Handlers Update
The handlers in `crates/api/src/handlers.rs` still use `StatusCode` directly. They need to be updated to use the new `ApiError` system.

**Example migration pattern:**
```rust
// OLD:
.map_err(|_| StatusCode::BAD_REQUEST)?;

// NEW:
.map_err(|_| ApiError::BadRequest(ErrorCode::ValidationInvalidMarket))?;
```

Then convert to response:
```rust
use crate::error_helpers::api_error_to_response;

// In handler:
let request = extract::Request::from_parts(parts, body);
let error = ApiError::BadRequest(ErrorCode::ValidationInvalidMarket);
return Ok(api_error_to_response(&request, error));
```

### Frontend Components
1. **Dropdown Menu Component**: The language switcher needs a dropdown. Either:
   - Install shadcn/ui dropdown-menu: `npx shadcn-ui@latest add dropdown-menu`
   - Or create a simple custom dropdown

2. **Error Normalization Layer**: Create `src/lib/error-handler.ts`:
   ```typescript
   export function normalizeApiError(response: Response) {
     // Parse ErrorResponse from backend
     // Map to user-friendly messages
     // Show request_id in details
   }
   ```

3. **Global Error Boundaries**: Update `app/error.tsx` and `app/not-found.tsx` to use translations

4. **Toast System**: Integrate error messages with toast notifications (using existing Radix UI toast)

### Database Migration
Run Prisma migration to add locale fields:
```bash
cd apps/web
pnpm prisma migrate dev --name add_locale_fields
```

### Worker/CLI Localization
- Add `--lang` flag to CLI commands
- Use I18n in worker error messages
- Store localized error messages in backtest_runs.error_message

## Testing Checklist

### Backend
- [ ] Test Arabic default when no header
- [ ] Test X-Lang=en returns English
- [ ] Test Accept-Language parsing
- [ ] Test error response format
- [ ] Test request_id propagation

### Frontend
- [ ] Test language switcher
- [ ] Test RTL layout in Arabic
- [ ] Test LTR layout in English
- [ ] Test user preference persistence
- [ ] Test error message display
- [ ] Test form validation messages

## Usage Examples

### Backend - Using Error System
```rust
use trading_i18n::{ApiError, ErrorCode};
use crate::error_helpers::api_error_to_response;

// In handler:
if req.symbols.is_empty() {
    let error = ApiError::Validation {
        code: ErrorCode::ValidationEmptySymbols,
        fields: None,
    };
    return Ok(api_error_to_response(&request, error));
}
```

### Frontend - Using Translations
```tsx
import { useTranslations } from 'next-intl';

export function MyComponent() {
  const t = useTranslations('common');
  
  return <button>{t('save')}</button>;
}
```

### Frontend - Error Handling
```tsx
try {
  const res = await fetch('/api/backtests', {...});
  if (!res.ok) {
    const error = await res.json();
    // error.code, error.message (localized), error.request_id
    toast.error(error.message);
  }
} catch (err) {
  toast.error(t('system.internal_error'));
}
```

## Build & Run Instructions

### Backend
```bash
# Format code
cargo fmt --all

# Build
cargo build

# Run tests
cargo test

# Run API
cargo run --bin trading-api
```

### Frontend
```bash
cd apps/web

# Install dependencies (if needed)
pnpm install

# Generate Prisma client
pnpm prisma generate

# Run migration
pnpm prisma migrate dev

# Run dev server
pnpm dev
```

## Key Design Decisions

1. **Arabic as Default**: All systems default to Arabic if no language preference is detected
2. **No URL Prefix**: We use cookies/DB instead of `/ar/` or `/en/` in URLs for cleaner UX
3. **Stable Error Codes**: Machine-readable codes remain stable across language changes
4. **Request ID**: Always included for support/debugging
5. **RTL Support**: Automatic direction switching based on locale
6. **Fallback Chain**: Arabic → English → key name

## Security Considerations

- ✅ No secrets in error details
- ✅ Request IDs for tracing (not sensitive)
- ✅ Structured error details (no stack traces to clients)
- ✅ Validation errors don't expose internal structure

## Next Steps

1. Run Prisma migration
2. Install/create dropdown-menu component
3. Update all handlers to use ApiError
4. Add error normalization layer in frontend
5. Update error boundaries with translations
6. Add worker/CLI localization
7. Comprehensive testing

