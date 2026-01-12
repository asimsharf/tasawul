import NextAuth from 'next-auth';
import { authConfig } from '@/lib/auth-config';

// Create NextAuth instance to get handlers
const { handlers } = NextAuth(authConfig);

// Export route handlers for Next.js App Router (only GET and POST allowed)
export const GET = handlers.GET;
export const POST = handlers.POST;

