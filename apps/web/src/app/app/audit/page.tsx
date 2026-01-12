import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { getTranslations, getLocale } from 'next-intl/server';
import { AuditLogClient } from '@/components/audit-log-client';

export default async function AuditPage() {
  const session = await requireAuth();
  const t = await getTranslations('audit');
  const locale = await getLocale();

  const membership = await prisma.membership.findFirst({
    where: { userId: session.user.id },
  });

  if (!membership) {
    return <div>{t('no_organization')}</div>;
  }

  const logs = await prisma.auditLog.findMany({
    where: { organizationId: membership.organizationId },
    include: { user: true },
    orderBy: { createdAt: 'desc' },
    take: 100,
  });

  return <AuditLogClient logs={logs} locale={locale} />;
}

