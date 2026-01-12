'use client';

import { useState } from 'react';
import { signIn } from 'next-auth/react';
import { useRouter } from 'next/navigation';
import { Button } from '@/components/ui/button';
import Link from 'next/link';
import { z } from 'zod';
import { useTranslations, useLocale } from 'next-intl';

export default function SignInPage() {
  const router = useRouter();
  const t = useTranslations('auth');
  const tValidation = useTranslations('validation');
  const locale = useLocale();
  const isRTL = locale === 'ar';
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const signInSchema = z.object({
    email: z.string().email(t('invalid_email')),
    password: z.string().min(8, t('password_min')),
  });

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);

    const validation = signInSchema.safeParse({ email, password });
    if (!validation.success) {
      const firstError = validation.error.errors[0];
      let errorMessage = firstError.message;
      if (firstError.path.includes('email')) {
        errorMessage = t('invalid_email');
      } else if (firstError.path.includes('password')) {
        errorMessage = t('password_min');
      }
      setError(errorMessage);
      setLoading(false);
      return;
    }

    try {
      const result = await signIn('credentials', {
        email,
        password,
        redirect: false,
      });

      if (result?.error) {
        setError(t('invalid_credentials'));
      } else {
        router.push('/app');
        router.refresh();
      }
    } catch (err) {
      setError(t('auth_error'));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center bg-muted/50" dir={isRTL ? 'rtl' : 'ltr'}>
      <div className="w-full max-w-md p-8 bg-card rounded-lg border shadow-sm">
        <h1 className="text-2xl font-bold mb-6">{t('sign_in')}</h1>
        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label htmlFor="email" className="block text-sm font-medium mb-1">
              {t('email')}
            </label>
            <input
              id="email"
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              className="w-full px-3 py-2 border rounded-md"
              required
            />
          </div>
          <div>
            <label htmlFor="password" className="block text-sm font-medium mb-1">
              {t('password')}
            </label>
            <input
              id="password"
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="w-full px-3 py-2 border rounded-md"
              required
            />
          </div>
          {error && (
            <div className="text-sm text-destructive">{error}</div>
          )}
          <Button type="submit" className="w-full" disabled={loading}>
            {loading ? t('signing_in') : t('sign_in')}
          </Button>
        </form>
        <p className="mt-4 text-sm text-center text-muted-foreground">
          {t('no_account')}{' '}
          <Link href="/auth/sign-up" className="text-primary hover:underline">
            {t('sign_up')}
          </Link>
        </p>
      </div>
    </div>
  );
}

