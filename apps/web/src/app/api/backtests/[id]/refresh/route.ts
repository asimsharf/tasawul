import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { getRustApiClient } from '@/server/rustApi';

export async function POST(
  request: Request,
  { params }: { params: Promise<{ id: string }> | { id: string } }
) {
  const session = await requireAuth();

  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
  });

  if (!membership) {
    return NextResponse.json(
      { error: 'No organization found' },
      { status: 400 }
    );
  }

  // Handle both Promise and direct params (for Next.js 14 and 15 compatibility)
  const resolvedParams = params instanceof Promise ? await params : params;

  const run = await prisma.backtestRun.findFirst({
    where: {
      id: resolvedParams.id,
      organizationId: membership.organizationId,
    },
  });

  if (!run) {
    return NextResponse.json({ error: 'Not found' }, { status: 404 });
  }

  // If no externalRunId, just return the current local state with metrics
  if (!run.externalRunId) {
    const runWithMetrics = await prisma.backtestRun.findFirst({
      where: { id: run.id },
      include: { metrics: true },
    });
    if (!runWithMetrics) {
      return NextResponse.json({ error: 'Not found' }, { status: 404 });
    }
    // Convert Decimal to number for JSON serialization
    const runSerialized = {
      ...runWithMetrics,
      initialCapital:
        typeof runWithMetrics.initialCapital === 'object' && 'toNumber' in runWithMetrics.initialCapital
          ? (runWithMetrics.initialCapital as any).toNumber()
          : Number(runWithMetrics.initialCapital),
    };
    return NextResponse.json(runSerialized);
  }

  try {
    // Fetch latest status from Rust API
    const client = await getRustApiClient(membership.organizationId);
    const rustData = await client.getBacktest(run.externalRunId);

    // Update local record
    const updated = await prisma.backtestRun.update({
      where: { id: run.id },
      data: {
        status: rustData.status,
        errorMessage: rustData.error_message || null,
        attempts: rustData.attempts,
        lastPolledAt: new Date(),
        ...(rustData.metrics && {
          metrics: {
            upsert: {
              create: {
                metricsJson: rustData.metrics,
              },
              update: {
                metricsJson: rustData.metrics,
              },
            },
          },
        }),
      },
      include: {
        metrics: true,
      },
    });

    // Convert Decimal to number for JSON serialization
    const updatedSerialized = {
      ...updated,
      initialCapital:
        typeof updated.initialCapital === 'object' && 'toNumber' in updated.initialCapital
          ? (updated.initialCapital as any).toNumber()
          : Number(updated.initialCapital),
    };

    return NextResponse.json(updatedSerialized);
  } catch (error) {
    console.error('Error refreshing backtest:', error);
    return NextResponse.json(
      { error: 'Failed to refresh backtest' },
      { status: 500 }
    );
  }
}

