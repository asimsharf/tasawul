import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { requireOrgAccess } from '@/lib/rbac';

export async function GET(
  request: Request,
  { params }: { params: { orgId: string } }
) {
  const session = await requireAuth();
  await requireOrgAccess(session.user.id, params.orgId);

  const org = await prisma.organization.findUnique({
    where: { id: params.orgId },
  });

  if (!org) {
    return NextResponse.json({ error: 'Organization not found' }, { status: 404 });
  }

  return NextResponse.json(org);
}

