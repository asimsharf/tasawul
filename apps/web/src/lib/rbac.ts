import { prisma } from './db';
import { Role } from '@prisma/client';

export { Role };

const ROLE_HIERARCHY: Record<Role, number> = {
  VIEWER: 0,
  MEMBER: 1,
  ADMIN: 2,
  OWNER: 3,
};

export function hasMinimumRole(userRole: Role, requiredRole: Role): boolean {
  return ROLE_HIERARCHY[userRole] >= ROLE_HIERARCHY[requiredRole];
}

export async function getUserRoleInOrg(
  userId: string,
  organizationId: string
): Promise<Role | null> {
  const membership = await prisma.membership.findUnique({
    where: {
      userId_organizationId: {
        userId,
        organizationId,
      },
    },
    select: {
      role: true,
    },
  });

  return membership?.role ?? null;
}

export async function requireOrgAccess(
  userId: string,
  organizationId: string,
  minRole: Role = Role.VIEWER
): Promise<{ role: Role }> {
  const membership = await prisma.membership.findUnique({
    where: {
      userId_organizationId: {
        userId,
        organizationId,
      },
    },
    select: {
      role: true,
    },
  });

  if (!membership) {
    throw new Error('Access denied: Not a member of this organization');
  }

  if (!hasMinimumRole(membership.role, minRole)) {
    throw new Error(`Access denied: Requires ${minRole} role or higher`);
  }

  return { role: membership.role };
}

