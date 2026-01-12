# Fixes Applied - Decimal Serialization & Module Resolution

**Date:** 2026-01-11

---

## ✅ **Issues Fixed**

### 1. **Prisma Decimal Serialization Warning** ✅
**Problem:** 
```
Warning: Only plain objects can be passed to Client Components from Server Components. Decimal objects are not supported.
```

**Root Cause:** Prisma's `Decimal` type cannot be serialized when passing data from server components to client components.

**Solution Applied:**
- ✅ Fixed `/app/app/backtests/[id]/page.tsx` - Convert `Decimal` to `number` before passing to client component
- ✅ Fixed `/app/api/backtests/[id]/route.ts` - Convert `Decimal` to `number` in API response
- ✅ Fixed `/app/api/backtests/[id]/refresh/route.ts` - Convert `Decimal` to `number` in both return paths
- ✅ Updated client component type definition to expect `number` instead of `Decimal`

**Files Changed:**
- `apps/web/src/app/app/backtests/[id]/page.tsx`
- `apps/web/src/app/api/backtests/[id]/route.ts`
- `apps/web/src/app/api/backtests/[id]/refresh/route.ts`
- `apps/web/src/components/backtest-details-client.tsx`

---

### 2. **Next.js Params Handling** ✅
**Problem:** Next.js 14/15 compatibility - `params` can be a Promise.

**Solution Applied:**
- ✅ Updated page component to handle both `Promise<{ id: string }>` and `{ id: string }`

**Files Changed:**
- `apps/web/src/app/app/backtests/[id]/page.tsx`

---

### 3. **ReactQueryDevtools Module Resolution Errors** ✅
**Problem:**
```
Error: Cannot find module './vendor-chunks/@tanstack+query-devtools@5.92.0.js'
```

**Root Cause:** Static import of `ReactQueryDevtools` causing webpack module resolution issues in Next.js build.

**Solution Applied:**
- ✅ Changed to dynamic import using `next/dynamic` with `ssr: false`
- ✅ This prevents SSR issues and module resolution errors

**Files Changed:**
- `apps/web/src/components/providers.tsx`

---

## 🔄 **Next Steps**

### **IMPORTANT: Restart Dev Server**

The `.next` directory has been cleared. You **MUST restart your Next.js dev server** for these fixes to take effect:

```bash
# Stop the current dev server (Ctrl+C)
# Then restart:
cd apps/web
pnpm dev
```

### **What to Expect After Restart:**

1. ✅ **Decimal warnings should disappear** - The conversion happens before data reaches client components
2. ✅ **Module resolution errors should be gone** - Dynamic import prevents webpack issues
3. ✅ **404 errors on report tab should stop** - Module errors were causing page failures
4. ✅ **All tabs should work correctly** - Metrics, Equity, Trades, Report

---

## 🧪 **Verification Steps**

After restarting the dev server:

1. **Check for Decimal warnings:**
   - Open browser console
   - Navigate to a backtest details page
   - Verify no "Decimal objects are not supported" warnings

2. **Test all tabs:**
   - Metrics tab - Should show metrics cards
   - Equity tab - Should show chart (if data available)
   - Trades tab - Should show trades table (if data available)
   - Report tab - Should show report (if available)

3. **Check terminal:**
   - No module resolution errors
   - No 404 errors on report tab
   - Clean compilation

---

## 📝 **Technical Details**

### **Decimal Conversion Pattern:**
```typescript
const runForClient = {
  ...run,
  initialCapital:
    typeof run.initialCapital === 'object' && 'toNumber' in run.initialCapital
      ? (run.initialCapital as any).toNumber()
      : Number(run.initialCapital),
};
```

This pattern:
- Checks if it's a Prisma Decimal object
- Converts using `.toNumber()` if it is
- Falls back to `Number()` for other types
- Works for both server components and API routes

### **Dynamic Import Pattern:**
```typescript
const ReactQueryDevtools = dynamic(
  () => import('@tanstack/react-query-devtools').then((mod) => ({
    default: mod.ReactQueryDevtools,
  })),
  { ssr: false }
);
```

This:
- Only loads in the browser (not during SSR)
- Prevents webpack module resolution issues
- Only loads in development mode

---

## ⚠️ **If Issues Persist**

If you still see warnings after restarting:

1. **Hard refresh browser** (Cmd+Shift+R / Ctrl+Shift+R)
2. **Clear browser cache**
3. **Check that all files were saved** - Verify the changes are in the files
4. **Check terminal output** - Look for any compilation errors

---

## ✅ **Status**

- ✅ Decimal serialization fixed in all locations
- ✅ Params handling fixed for Next.js 14/15
- ✅ ReactQueryDevtools import fixed
- ✅ `.next` directory cleared
- ⏳ **Waiting for dev server restart**

**All fixes are complete. Please restart your dev server to apply them.**
