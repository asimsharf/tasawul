# Setting Up API Credentials

The frontend needs API credentials to communicate with the Rust API. You have two options:

## Option 1: Development Fallback (Quick Setup)

For local development, you can use environment variables instead of creating credentials in the database.

Add these to `/apps/web/.env.local`:

```bash
# Development API Key (optional - for quick dev setup)
DEV_API_KEY=your-api-key-here
DEV_RUST_API_BASE_URL=http://localhost:3001
```

**To get an API key:**
```bash
cd /Users/asimsharf/Desktop/Tadawul
cargo run --bin trading-cli -- create-api-key --label "dev"
```

Copy the API key and add it to `.env.local` as `DEV_API_KEY`.

**Note:** This only works in development mode (`NODE_ENV !== 'production'`).

---

## Option 2: Create API Credential via UI (Production Setup)

1. **Create an API key** (if you haven't already):
   ```bash
   cd /Users/asimsharf/Desktop/Tadawul
   cargo run --bin trading-cli -- create-api-key --label "dev"
   ```
   **⚠️ IMPORTANT:** Save the API key immediately - it cannot be retrieved later!

2. **Go to Organization Settings**:
   - Navigate to: `http://localhost:3000/app/orgs/[your-org-slug]/settings`
   - Or click on your organization name in the top right → Settings

3. **Add API Credential**:
   - Scroll to the "API Credentials" section
   - Fill in:
     - **Label**: e.g., "Development"
     - **API Base URL**: `http://localhost:3001`
     - **API Key**: Paste the API key from step 1
   - Click "Test Connection" to verify
   - Click "Create Credential"

4. **The credential will be encrypted and stored** in the database.

---

## Quick Start (Recommended for Development)

1. Create API key:
   ```bash
   cd /Users/asimsharf/Desktop/Tadawul
   cargo run --bin trading-cli -- create-api-key --label "dev"
   ```

2. Add to `/apps/web/.env.local`:
   ```bash
   DEV_API_KEY=<paste-api-key-here>
   DEV_RUST_API_BASE_URL=http://localhost:3001
   ```

3. Restart the Next.js dev server:
   ```bash
   cd apps/web
   pnpm dev
   ```

The frontend will now use the API key from the environment variable automatically!

---

## Troubleshooting

### "No active API credential found"
- Make sure you've either:
  - Set `DEV_API_KEY` in `.env.local` (for development), OR
  - Created an API credential in Organization Settings

### "ENCRYPTION_KEY environment variable is not set"
- Add `ENCRYPTION_KEY` to `/apps/web/.env.local`:
  ```bash
  ENCRYPTION_KEY=$(openssl rand -base64 32)
  ```
  Or generate manually:
  ```bash
  openssl rand -base64 32
  ```

### API key not working
- Verify the API key is correct (create a new one if needed)
- Check that the Rust API is running on the correct port (default: 3001)
- Test the API key directly:
  ```bash
  curl -H "X-API-Key: <your-api-key>" http://localhost:3001/health
  ```

