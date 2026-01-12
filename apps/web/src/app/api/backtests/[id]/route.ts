import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { notFound } from 'next/navigation';

export async function GET(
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
    include: {
      metrics: true,
    },
  });

  if (!run) {
    return NextResponse.json({ error: 'Not found' }, { status: 404 });
  }

  // Convert Decimal to number for JSON serialization
  const runSerialized = {
    ...run,
    initialCapital:
      typeof run.initialCapital === 'object' && 'toNumber' in run.initialCapital
        ? (run.initialCapital as any).toNumber()
        : Number(run.initialCapital),
  };

  return NextResponse.json(runSerialized);
}

