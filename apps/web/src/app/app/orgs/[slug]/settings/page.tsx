import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { notFound } from 'next/navigation';
import { OrgSettingsClient } from '@/components/org-settings-client';
import { requireOrgAccess } from '@/lib/rbac';

export default async function OrgSettingsPage({
  params,
}: {
  params: { slug: string };
}) {
  const session = await requireAuth();

  const org = await prisma.organization.findUnique({
    where: { slug: params.slug },
    include: {
      memberships: {
        include: { user: true },
      },
      invites: true,
      apiCredentials: {
        orderBy: { createdAt: 'desc' },
      },
    },
  });

  if (!org) {
    notFound();
  }

  await requireOrgAccess(session.user.id, org.id);

  return <OrgSettingsClient org={org} />;
}

