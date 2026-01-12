# Fix for "Not Found" Error with next-intl

## Issue
The root route `/` is showing "Not Found" even though `src/app/page.tsx` exists.

## Root Cause
When using `localePrefix: 'never'` with next-intl, the middleware might be interfering with the root route resolution.

## Solution

The issue is that next-intl with `localePrefix: 'never'` requires pages to work with the i18n system. The root page should work, but there might be a caching or configuration issue.

### Quick Fix Options:

**Option 1: Restart dev server**
```bash
# Stop the server (Ctrl+C)
cd apps/web
rm -rf .next
pnpm dev
```

**Option 2: Verify the page is accessible**
The page at `src/app/page.tsx` should be a server component (no 'use client'). It currently is correct.

**Option 3: Check if messages are loading**
The error might be in `src/i18n/request.ts` if messages fail to load. We've added error handling, but verify the messages files exist:
- `messages/ar.json` ✓
- `messages/en.json` ✓

**Option 4: Temporary workaround - use locale prefix**
If the issue persists, we can switch to using locale prefixes (`/ar/`, `/en/`) instead of `localePrefix: 'never'`. This is more standard for next-intl.

## Current Status

✅ Database migration complete (locale columns added)
✅ Prisma client regenerated
✅ Translation files exist
✅ Middleware configured
✅ Root page exists

The server should work after a clean restart. If it doesn't, the next-intl configuration might need adjustment.

## Test

After restarting, visit:
- `http://localhost:3000/` - Should show landing page
- `http://localhost:3000/auth/sign-in` - Should work
- `http://localhost:3000/app` - Should redirect if not logged in

