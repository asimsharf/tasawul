import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { testRustApiConnection } from '@/server/rustApi';
import { z } from 'zod';

const testSchema = z.object({
  apiBaseUrl: z.string().url(),
  apiKey: z.string().min(1),
});

export async function POST(request: Request) {
  await requireAuth();

  const body = await request.json();
  const validation = testSchema.safeParse(body);

  if (!validation.success) {
    return NextResponse.json(
      { error: validation.error.errors[0].message },
      { status: 400 }
    );
  }

  try {
    const success = await testRustApiConnection(
      validation.data.apiBaseUrl,
      validation.data.apiKey
    );

    if (success) {
      return NextResponse.json({ success: true });
    } else {
      return NextResponse.json(
        { error: 'Connection test failed' },
        { status: 400 }
      );
    }
  } catch (error) {
    console.error('Error testing connection:', error);
    return NextResponse.json(
      { error: 'Failed to test connection' },
      { status: 500 }
    );
  }
}

