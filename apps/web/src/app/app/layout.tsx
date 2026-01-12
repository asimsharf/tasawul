import { requireAuth } from '@/lib/auth';
import { AppLayout } from '@/components/app-layout';

export default async function AppLayoutWrapper({
  children,
}: {
  children: React.ReactNode;
}) {
  await requireAuth();
  return <AppLayout>{children}</AppLayout>;
}

