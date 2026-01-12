import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { redirect } from 'next/navigation';
import { DashboardClient } from '@/components/dashboard-client';

export default async function DashboardPage() {
  const session = await requireAuth();

  // Get user's first organization
  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
    include: { organization: true },
  });

  if (!membership) {
    redirect('/app/orgs');
  }

  const orgId = membership.organizationId;

  // Get backtest stats
  const [total, running, completed, failed] = await Promise.all([
    prisma.backtestRun.count({ where: { organizationId: orgId } }),
    prisma.backtestRun.count({
      where: { organizationId: orgId, status: 'running' },
    }),
    prisma.backtestRun.count({
      where: { organizationId: orgId, status: 'completed' },
    }),
    prisma.backtestRun.count({
      where: { organizationId: orgId, status: 'failed' },
    }),
  ]);

  // Get recent runs
  const recentRuns = await prisma.backtestRun.findMany({
    where: { organizationId: orgId },
    orderBy: { createdAt: 'desc' },
    take: 10,
    select: {
      id: true,
      market: true,
      strategy: true,
      status: true,
      createdAt: true,
      externalRunId: true,
    },
  });

  return (
    <DashboardClient
      total={total}
      running={running}
      completed={completed}
      failed={failed}
      recentRuns={recentRuns}
    />
  );
}

