import type { Metadata } from "next";
import { Inter } from "next/font/google";
import "./globals.css";
import { Providers } from "@/components/providers";
import { NextIntlClientProvider } from 'next-intl';
import { getLocale, getMessages } from 'next-intl/server';

// Inter font only supports Latin characters
// For Arabic, we'll use system fonts (fallback in CSS)
const inter = Inter({ subsets: ["latin"] });

export const metadata: Metadata = {
  title: "Trading Platform",
  description: "Professional trading backtest platform",
};

export default async function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  let locale = 'ar';
  let messages = {};
  let isRTL = true;

  try {
    locale = await getLocale();
    messages = await getMessages();
    isRTL = locale === 'ar';
  } catch (error) {
    // Fallback if locale/messages fail to load (e.g., when middleware is bypassed)
    // This is expected for /app routes that bypass next-intl middleware
    try {
      messages = (await import(`../../messages/ar.json`)).default;
    } catch {
      // If messages file doesn't exist, use empty object
      messages = {};
    }
    // Keep default locale as 'ar' and isRTL as true
  }

  return (
    <html lang={locale} dir={isRTL ? 'rtl' : 'ltr'} suppressHydrationWarning>
      <body className={isRTL ? '' : inter.className} suppressHydrationWarning>
        <NextIntlClientProvider messages={messages}>
          <Providers>{children}</Providers>
        </NextIntlClientProvider>
      </body>
    </html>
  );
}

