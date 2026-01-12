import { NextRequest, NextResponse } from 'next/server';
import createMiddleware from 'next-intl/middleware';

const intlMiddleware = createMiddleware({
  locales: ['ar', 'en'],
  defaultLocale: 'ar',
  localePrefix: 'never',
  localeDetection: false
});

export default function middleware(request: NextRequest) {
  const pathname = request.nextUrl.pathname;
  
  // Bypass next-intl for routes that don't need it to avoid conflicts
  // This includes root, auth routes, and app routes (they handle i18n internally if needed)
  if (
    pathname === '/' || 
    pathname === '' || 
    pathname === '/app' ||
    pathname.startsWith('/auth/') ||
    pathname.startsWith('/app/')
  ) {
    // Let Next.js handle these routes directly
    return NextResponse.next();
  }
  
  // Apply next-intl middleware for all other routes
  return intlMiddleware(request);
}

export const config = {
  // Match all routes except API, Next.js internals, and static files
  matcher: ['/((?!api|_next|_vercel|.*\\..*).*)']
};

