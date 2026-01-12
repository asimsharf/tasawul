# Fixing Frontend 404 on Root Route

## Issue
The root route `/` is returning 404 even though `src/app/page.tsx` exists.

## Root Cause
When using `next-intl` with `localePrefix: 'never'`, the middleware can interfere with route resolution, especially for the root route.

## Solution Applied

1. **Updated middleware** to use a function wrapper instead of direct export
2. **Fixed TypeScript errors** in NextAuth configuration

## Next Steps

### 1. Restart the Dev Server

The middleware change requires a server restart:

```bash
cd apps/web
# Stop current server (Ctrl+C)
rm -rf .next  # Clear cache
pnpm dev      # Restart
```

### 2. Verify the Fix

Visit `http://localhost:3000/` - you should see the landing page.

### 3. If Still Not Working

If you still see 404, try this alternative approach:

**Option A: Temporarily disable i18n middleware**

Comment out the middleware temporarily to test:

```typescript
// apps/web/src/middleware.ts
export default function middleware(request: NextRequest) {
  // Temporarily bypass i18n to test
  return NextResponse.next();
}
```

If this works, the issue is with next-intl configuration.

**Option B: Use locale prefixes**

Switch to using locale prefixes in URLs (more standard for next-intl):

1. Update `middleware.ts`:
```typescript
export default createMiddleware({
  locales: ['ar', 'en'],
  defaultLocale: 'ar',
  // Remove localePrefix: 'never'
});
```

2. Access pages with locale:
- `http://localhost:3000/ar/` (Arabic)
- `http://localhost:3000/en/` (English)

**Option C: Check Next.js version compatibility**

Ensure `next-intl` version is compatible with Next.js 14.2.35:
```bash
cd apps/web
pnpm list next-intl next
```

## Current Configuration

- **Next.js**: 14.2.35
- **next-intl**: 4.7.0
- **Middleware**: `src/middleware.ts` with `localePrefix: 'never'`
- **Page**: `src/app/page.tsx` exists and is valid

## Debugging

Check the Next.js terminal output for:
- Compilation errors
- Route resolution messages
- Middleware execution logs

If you see "GET / 404", the route is not being resolved correctly by Next.js.

