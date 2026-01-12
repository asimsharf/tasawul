import { getRequestConfig } from 'next-intl/server';
import { cookies } from 'next/headers';
import { prisma } from '@/lib/db';
import { auth } from '@/lib/auth-config';

export default getRequestConfig(async () => {
  // Default to Arabic
  let locale = 'ar';

  // Try to get locale from cookie first (for quick switching)
  const cookieStore = await cookies();
  const localeCookie = cookieStore.get('NEXT_LOCALE');
  if (localeCookie?.value && ['ar', 'en'].includes(localeCookie.value)) {
    locale = localeCookie.value;
  } else {
    // Try to get from user preference in DB
    try {
      const session = await auth();
      if (session?.user?.id) {
        // Use findUnique without select to get all fields, then check locale
        // This works even if Prisma client hasn't been fully regenerated
        const user = await prisma.user.findUnique({
          where: { id: session.user.id },
        });
        // Type assertion to safely access locale
        const userLocale = (user as any)?.locale;
        if (userLocale && ['ar', 'en'].includes(userLocale)) {
          locale = userLocale;
        }
      }
    } catch (error) {
      // Fallback to default if DB query fails
      // This should not happen now that migration is run, but keep for safety
    }
  }

  try {
    return {
      locale,
      messages: (await import(`../../messages/${locale}.json`)).default,
    };
  } catch (error) {
    // Fallback if messages file doesn't exist
    console.error(`Failed to load messages for locale ${locale}:`, error);
    return {
      locale: 'ar',
      messages: (await import(`../../messages/ar.json`)).default,
    };
  }
});

