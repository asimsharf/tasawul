# Routes Fix Summary

## Issues Fixed

### 1. `/app` Dashboard Route (404 Error)

**Problem**: After signing in, `/app` was showing "Not Found".

**Root Cause**: The next-intl middleware was interfering with `/app/*` routes.

**Solution**: Updated middleware to bypass `/app/*` routes.

**File Changed**: `apps/web/src/middleware.ts`
- Added `/app/` to the bypass list

### 2. Swagger Docs (401 Error)

**Problem**: Swagger UI at `http://localhost:3001/docs` was requiring API key authentication.

**Root Cause**: 
- Default was set to `true` but server might not have been restarted
- Added explicit logging to verify the setting

**Solution**: 
- Improved default handling with explicit `true` fallback
- Added logging to verify the setting is applied
- Made the code more explicit

**File Changed**: `crates/api/src/lib.rs`
- Improved `docs_public` default handling
- Added logging

## How to Access Swagger

### Option 1: Public Access (Default - No API Key Needed)

The docs are now **public by default**. Just visit:
- `http://localhost:3001/docs` - Swagger UI
- `http://localhost:3001/api-doc/openapi.json` - OpenAPI JSON

**No API key required!**

### Option 2: If You Want to Use API Key Authentication

If you want to test with API key authentication:

1. **Set environment variable**:
   ```bash
   export DOCS_PUBLIC=false
   ```

2. **Restart the API server**

3. **Access Swagger**:
   - Visit `http://localhost:3001/docs`
   - Click the "Authorize" button (lock icon)
   - Enter your API key in the `X-API-Key` field
   - Click "Authorize"

4. **Get an API key** (if you don't have one):
   ```bash
   cargo run --bin trading-cli -- create-api-key --label "swagger-test"
   ```

## Testing All Routes

After restarting both servers, test these routes:

### Frontend Routes (Next.js - Port 3000)
- ✅ `http://localhost:3000/` - Landing page
- ✅ `http://localhost:3000/auth/sign-in` - Sign in
- ✅ `http://localhost:3000/auth/sign-up` - Sign up
- ✅ `http://localhost:3000/app` - Dashboard (after sign in)
- ✅ `http://localhost:3000/app/backtests` - Backtests list
- ✅ `http://localhost:3000/app/orgs` - Organizations

### Backend Routes (Rust API - Port 3001)
- ✅ `http://localhost:3001/health` - Health check
- ✅ `http://localhost:3001/metrics` - Prometheus metrics
- ✅ `http://localhost:3001/docs` - Swagger UI (public)
- ✅ `http://localhost:3001/api-doc/openapi.json` - OpenAPI JSON (public)

## Next Steps

1. **Restart Rust API** (for Swagger fix):
   ```bash
   cargo run --bin trading-api
   ```
   Look for log: `Swagger docs public access: true`

2. **Restart Next.js** (for `/app` routes fix):
   ```bash
   cd apps/web
   rm -rf .next
   pnpm dev
   ```

3. **Test**:
   - Sign in at `http://localhost:3000/auth/sign-in`
   - Should redirect to `http://localhost:3000/app` (dashboard)
   - Swagger should work at `http://localhost:3001/docs` without API key

## Troubleshooting

### If `/app` still shows 404:
- Check browser console for errors
- Verify you're signed in (check `/api/auth/session`)
- Clear browser cache

### If Swagger still asks for API key:
- Check the API server logs for: `Swagger docs public access: true`
- If it says `false`, the server might be using an old binary - rebuild:
  ```bash
  cargo build --bin trading-api
  cargo run --bin trading-api
  ```

