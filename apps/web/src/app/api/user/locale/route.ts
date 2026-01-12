import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { prisma } from '@/lib/db';
import { z } from 'zod';

const localeSchema = z.object({
  locale: z.enum(['ar', 'en']),
});

export async function POST(request: Request) {
  const session = await requireAuth();

  try {
    const body = await request.json();
    const validation = localeSchema.safeParse(body);

    if (!validation.success) {
      return NextResponse.json(
        { error: 'Invalid locale. Must be "ar" or "en"' },
        { status: 400 }
      );
    }

    await prisma.user.update({
      where: { id: session.user.id },
      data: { locale: validation.data.locale },
    });

    return NextResponse.json({ success: true, locale: validation.data.locale });
  } catch (error) {
    console.error('Error updating user locale:', error);
    return NextResponse.json(
      { error: 'Failed to update locale' },
      { status: 500 }
    );
  }
}

