import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { getTranslations } from 'next-intl/server';
import { BacktestsListClient } from '@/components/backtests-list-client';

export default async function BacktestsPage() {
  const session = await requireAuth();
  const t = await getTranslations('backtests');

  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
  });

  if (!membership) {
    return <div>{t('no_organization')}</div>;
  }

  const runs = await prisma.backtestRun.findMany({
    where: { organizationId: membership.organizationId },
    orderBy: { createdAt: 'desc' },
    take: 50,
  });

  // Convert Decimal to number for client component (Prisma Decimal cannot be serialized)
  const runsForClient = runs.map((run) => ({
    ...run,
    initialCapital:
      typeof run.initialCapital === 'object' && 'toNumber' in run.initialCapital
        ? (run.initialCapital as any).toNumber()
        : Number(run.initialCapital),
  }));

  return <BacktestsListClient runs={runsForClient} />;
}

