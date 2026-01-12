import { auth } from '@/lib/auth-config';
import { redirect } from 'next/navigation';

export async function requireAuth() {
  const session = await auth();
  if (!session?.user) {
    redirect('/auth/sign-in');
  }
  return session;
}

export async function getSession() {
  return auth();
}

