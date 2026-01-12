import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { notFound } from 'next/navigation';
import { BacktestDetailsClient } from '@/components/backtest-details-client';

export default async function BacktestDetailsPage({
  params,
}: {
  params: Promise<{ id: string }> | { id: string };
}) {
  const session = await requireAuth();

  // Handle both Promise and direct params (for Next.js 14 and 15 compatibility)
  const resolvedParams = params instanceof Promise ? await params : params;

  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
  });

  if (!membership) {
    return <div>No organization found</div>;
  }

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
    notFound();
  }

  // Convert Decimal to number for client component (Prisma Decimal cannot be serialized)
  // This must be done before passing to client component
  const runForClient = {
    ...run,
    initialCapital:
      typeof run.initialCapital === 'object' && 'toNumber' in run.initialCapital
        ? (run.initialCapital as any).toNumber()
        : Number(run.initialCapital),
  };

  return <BacktestDetailsClient run={runForClient} />;
}

