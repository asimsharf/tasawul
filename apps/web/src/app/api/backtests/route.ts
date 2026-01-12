import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { getRustApiClient } from '@/server/rustApi';
import { z } from 'zod';
import { AuditAction } from '@prisma/client';

const createBacktestSchema = z.object({
  market: z.enum(['US', 'TADAWUL']),
  symbols: z.array(z.string()).min(1),
  start_date: z.string(),
  end_date: z.string(),
  strategy: z.string(),
  initial_capital: z.number().positive(),
});

export async function POST(request: Request) {
  const session = await requireAuth();

  // Get user's first organization (TODO: use org from context)
  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
  });

  if (!membership) {
    return NextResponse.json(
      { error: 'No organization found' },
      { status: 400 }
    );
  }

  const body = await request.json();
  const validation = createBacktestSchema.safeParse(body);

  if (!validation.success) {
    return NextResponse.json(
      { error: validation.error.errors[0].message },
      { status: 400 }
    );
  }

  try {
    // Create local backtest run record
    // Create dates once to ensure consistency
    const startDate = new Date(validation.data.start_date);
    const endDate = new Date(validation.data.end_date);
    
    const backtestRun = await prisma.backtestRun.create({
      data: {
        organizationId: membership.organizationId,
        market: validation.data.market,
        symbols: validation.data.symbols,
        startDate: startDate,
        endDate: endDate,
        strategy: validation.data.strategy,
        initialCapital: validation.data.initial_capital, // Prisma Decimal accepts number
        status: 'queued',
      },
    });

    // Call Rust API
    try {
      const client = await getRustApiClient(membership.organizationId);
      const rustResponse = await client.createBacktest({
        market: validation.data.market,
        symbols: validation.data.symbols,
        start_date: validation.data.start_date,
        end_date: validation.data.end_date,
        strategy: validation.data.strategy,
        initial_capital: validation.data.initial_capital,
        organization_id: membership.organizationId,
      });

      // Update with external run ID
      await prisma.backtestRun.update({
        where: { id: backtestRun.id },
        data: { externalRunId: rustResponse.id },
      });
    } catch (rustError) {
      // Update status to failed
      await prisma.backtestRun.update({
        where: { id: backtestRun.id },
        data: {
          status: 'failed',
          errorMessage: rustError instanceof Error ? rustError.message : 'Unknown error',
        },
      });

      return NextResponse.json(
        { error: 'Failed to enqueue backtest in Rust API', details: rustError instanceof Error ? rustError.message : 'Unknown error' },
        { status: 500 }
      );
    }

    // Create audit log
    await prisma.auditLog.create({
      data: {
        userId: session.user.id,
        organizationId: membership.organizationId,
        action: AuditAction.BACKTEST_CREATED,
        metaJson: {
          backtestRunId: backtestRun.id,
          market: validation.data.market,
          strategy: validation.data.strategy,
        },
      },
    });

    return NextResponse.json({ id: backtestRun.id });
  } catch (error) {
    console.error('Error creating backtest:', error);
    const errorMessage = error instanceof Error ? error.message : 'Unknown error';
    return NextResponse.json(
      { error: 'Failed to create backtest', details: errorMessage },
      { status: 500 }
    );
  }
}

