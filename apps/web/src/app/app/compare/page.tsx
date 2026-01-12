import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { CompareClient } from '@/components/compare-client';
import { getTranslations } from 'next-intl/server';

export default async function ComparePage() {
  const session = await requireAuth();
  const t = await getTranslations('compare');

  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
  });

  if (!membership) {
    return <div>{t('no_organization')}</div>;
  }

  const runs = await prisma.backtestRun.findMany({
    where: {
      organizationId: membership.organizationId,
      status: 'completed',
    },
    include: {
      metrics: true,
    },
    orderBy: { createdAt: 'desc' },
    take: 100,
  });

  return <CompareClient runs={runs} />;
}

