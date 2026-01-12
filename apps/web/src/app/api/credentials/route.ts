import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { encryptApiKey, getKeyHint } from '@/lib/encryption';
import { requireOrgAccess, Role } from '@/lib/rbac';
import { z } from 'zod';
import { AuditAction } from '@prisma/client';

const createCredentialSchema = z.object({
  organizationId: z.string(),
  label: z.string().min(1),
  apiBaseUrl: z.string().url(),
  apiKey: z.string().min(1),
});

export async function POST(request: Request) {
  const session = await requireAuth();

  const body = await request.json();
  const validation = createCredentialSchema.safeParse(body);

  if (!validation.success) {
    return NextResponse.json(
      { error: validation.error.errors[0].message },
      { status: 400 }
    );
  }

  await requireOrgAccess(session.user.id, validation.data.organizationId, Role.ADMIN);

  const encryptionKey = process.env.ENCRYPTION_KEY;
  if (!encryptionKey) {
    return NextResponse.json(
      { error: 'Encryption key not configured' },
      { status: 500 }
    );
  }

  try {
    // Deactivate all existing credentials for this org
    await prisma.apiCredential.updateMany({
      where: {
        organizationId: validation.data.organizationId,
        isActive: true,
      },
      data: {
        isActive: false,
      },
    });

    const encryptedKey = encryptApiKey(validation.data.apiKey, encryptionKey);
    const keyHint = getKeyHint(validation.data.apiKey);

    const credential = await prisma.apiCredential.create({
      data: {
        organizationId: validation.data.organizationId,
        label: validation.data.label,
        apiBaseUrl: validation.data.apiBaseUrl,
        encryptedApiKey: encryptedKey,
        keyHint,
        isActive: true,
      },
    });

    await prisma.auditLog.create({
      data: {
        userId: session.user.id,
        organizationId: validation.data.organizationId,
        action: AuditAction.API_CREDENTIAL_CREATED,
        metaJson: {
          credentialId: credential.id,
          label: credential.label,
        },
      },
    });

    return NextResponse.json({ id: credential.id });
  } catch (error) {
    console.error('Error creating credential:', error);
    const errorMessage = error instanceof Error ? error.message : 'Failed to create credential';
    return NextResponse.json(
      { error: errorMessage },
      { status: 500 }
    );
  }
}

