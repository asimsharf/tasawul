import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { OrganizationsClient } from '@/components/organizations-client';

export default async function OrganizationsPage() {
  const session = await requireAuth();

  const memberships = await prisma.membership.findMany({
    where: { userId: session.user.id },
    include: { organization: true },
  });

  const orgs = memberships.map((m) => ({
    id: m.organization.id,
    name: m.organization.name,
    slug: m.organization.slug,
    role: m.role,
  }));

  return <OrganizationsClient initialOrgs={orgs} />;
}

