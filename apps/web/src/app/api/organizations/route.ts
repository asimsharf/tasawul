import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';

export async function GET() {
  const session = await requireAuth();

  const memberships = await prisma.membership.findMany({
    where: { userId: session.user.id },
    include: { organization: true },
  });

  const orgs = memberships.map((m) => m.organization);

  return NextResponse.json(orgs);
}

export async function POST(request: Request) {
  const session = await requireAuth();

  const body = await request.json();
  const { name } = body;

  if (!name || typeof name !== 'string' || name.length < 2) {
    return NextResponse.json(
      { error: 'Organization name must be at least 2 characters' },
      { status: 400 }
    );
  }

  const slug = `${name.toLowerCase().replace(/\s+/g, '-')}-${Date.now()}`;

  const org = await prisma.organization.create({
    data: {
      name,
      slug,
      memberships: {
        create: {
          userId: session.user.id,
          role: 'OWNER',
        },
      },
    },
  });

  return NextResponse.json(org);
}

