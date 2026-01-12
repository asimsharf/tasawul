# Prisma Schema Fixes - Complete Summary

## Issue
The database has a mixed schema with both Prisma-created columns (camelCase) and Rust-created columns (snake_case), causing type mismatches and mapping errors.

## Complete Fix Applied

### 1. Column Type Fixes

**`initialCapital`** - Changed from `String` to `Decimal`:
```prisma
initialCapital Decimal @map("initial_capital") @db.Decimal(20, 8)
```
- Database column: `initial_capital` (numeric(20,8))
- Prisma now correctly maps to Decimal type

### 2. Column Mappings (Final Configuration)

| Prisma Field | Database Column | Mapping | Notes |
|-------------|----------------|---------|-------|
| `startDate` | `start_date` | ✅ Mapped | Rust needs snake_case |
| `endDate` | `end_date` | ✅ Mapped | Rust needs snake_case |
| `initialCapital` | `initial_capital` | ✅ Mapped | Rust needs snake_case, Decimal type |
| `execConfig` | `exec_config` | ✅ Mapped | Rust needs snake_case |
| `errorMessage` | `error_message` | ✅ Mapped | Rust needs snake_case |
| `createdAt` | `createdAt` | No mapping | Prisma camelCase |
| `updatedAt` | `updatedAt` | No mapping | Prisma camelCase |
| `externalRunId` | `externalRunId` | No mapping | Prisma camelCase |
| `lastPolledAt` | `lastPolledAt` | No mapping | Prisma camelCase |

### 3. Code Changes

**API Route** (`apps/web/src/app/api/backtests/route.ts`):
- Changed `initialCapital: validation.data.initial_capital.toString()` 
- To: `initialCapital: validation.data.initial_capital` (Prisma Decimal accepts number)

**Component** (`apps/web/src/components/backtest-details-client.tsx`):
- Updated to handle Prisma Decimal type correctly:
```typescript
${typeof run.initialCapital === 'object' && 'toNumber' in run.initialCapital 
  ? (run.initialCapital as any).toNumber().toLocaleString() 
  : Number(run.initialCapital).toLocaleString()}
```

## Verification Steps

1. ✅ Prisma client regenerated: `pnpm prisma generate`
2. ✅ All column mappings verified against database schema
3. ✅ Type mismatches fixed (String → Decimal for initialCapital)
4. ✅ Code updated to handle Decimal type

## Next Steps

1. **Restart Next.js dev server** to pick up Prisma client changes
2. **Try creating a backtest** - should work now
3. If TypeScript errors persist about `AuditAction`, restart TypeScript server in your IDE

## Database Schema Reference

The `backtest_runs` table has:
- Prisma columns: `createdAt`, `updatedAt`, `externalRunId`, `lastPolledAt`, `execConfig` (camelCase)
- Rust columns: `start_date`, `end_date`, `initial_capital`, `exec_config`, `error_message` (snake_case)
- Mixed: `organizationId` (camelCase, used by both)

All mappings are now correct and compatible with both Prisma and Rust API.

