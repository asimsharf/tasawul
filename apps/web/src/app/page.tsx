import Link from 'next/link';
import { Button } from '@/components/ui/button';
import { getTranslations } from 'next-intl/server';
import { getLocale } from 'next-intl/server';

export default async function LandingPage() {
  const t = await getTranslations('landing');
  const tAuth = await getTranslations('auth');
  const locale = await getLocale();
  const isRTL = locale === 'ar';

  return (
    <div className="min-h-screen bg-gradient-to-b from-background to-muted" dir={isRTL ? 'rtl' : 'ltr'}>
      <div className="container mx-auto px-4 py-16">
        <div className="max-w-4xl mx-auto text-center">
          <h1 className="text-5xl font-bold mb-6">
            {t('title')}
          </h1>
          <p className="text-xl text-muted-foreground mb-8">
            {t('description')}
          </p>
          <div className={`flex gap-4 justify-center ${isRTL ? 'flex-row-reverse' : ''}`}>
            <Button asChild size="lg">
              <Link href="/auth/sign-up">{t('get_started')}</Link>
            </Button>
            <Button asChild variant="outline" size="lg">
              <Link href="/auth/sign-in">{tAuth('sign_in')}</Link>
            </Button>
          </div>
        </div>

        <div className={`mt-24 grid md:grid-cols-3 gap-8 max-w-5xl mx-auto ${isRTL ? 'rtl' : 'ltr'}`}>
          <div className="p-6 rounded-lg border bg-card">
            <h3 className="text-xl font-semibold mb-2">{t('multi_market_title')}</h3>
            <p className="text-muted-foreground">
              {t('multi_market_desc')}
            </p>
          </div>
          <div className="p-6 rounded-lg border bg-card">
            <h3 className="text-xl font-semibold mb-2">{t('analytics_title')}</h3>
            <p className="text-muted-foreground">
              {t('analytics_desc')}
            </p>
          </div>
          <div className="p-6 rounded-lg border bg-card">
            <h3 className="text-xl font-semibold mb-2">{t('collaboration_title')}</h3>
            <p className="text-muted-foreground">
              {t('collaboration_desc')}
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}

