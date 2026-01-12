import { NextResponse } from 'next/server';
import { requireAuth } from '@/lib/auth';
import { getRustApiClient } from '@/server/rustApi';
import { prisma } from '@/lib/db';

export async function GET(request: Request) {
  const session = await requireAuth();

  const { searchParams } = new URL(request.url);
  const market = searchParams.get('market');

  if (!market) {
    return NextResponse.json(
      { error: 'Market parameter is required' },
      { status: 400 }
    );
  }

  try {
    // Get user's first organization
    const membership = await prisma.membership.findFirst({
      where: { userId: session.user.id },
      include: { organization: true },
    });

    if (!membership) {
      return NextResponse.json(
        { error: 'No organization found. Please create an organization first.' },
        { status: 400 }
      );
    }

    const client = await getRustApiClient(membership.organizationId);
    const symbols = await client.getSymbols(market);
    
    // Return symbols array (already extracted from items in rustApi.ts)
    return NextResponse.json(symbols);
  } catch (error) {
    console.error('Error fetching symbols:', error);
    const errorMessage = error instanceof Error ? error.message : 'Failed to fetch symbols';
    
    // Provide helpful error message for missing API credentials
    if (errorMessage.includes('No active API credential')) {
      return NextResponse.json(
        { 
          error: 'API credential not configured. Please go to Organization Settings and add an API credential, or set DEV_API_KEY environment variable for development.',
          code: 'NO_API_CREDENTIAL'
        },
        { status: 400 }
      );
    }
    
    return NextResponse.json(
      { error: errorMessage },
      { status: 500 }
    );
  }
}

