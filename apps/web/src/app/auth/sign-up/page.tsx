'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { Button } from '@/components/ui/button';
import Link from 'next/link';
import { z } from 'zod';
import { useTranslations, useLocale } from 'next-intl';

export default function SignUpPage() {
  const router = useRouter();
  const t = useTranslations('auth');
  const locale = useLocale();
  const isRTL = locale === 'ar';
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const signUpSchema = z.object({
    name: z.string().min(2, t('name_min')),
    email: z.string().email(t('invalid_email')),
    password: z.string().min(8, t('password_min')),
  });

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);

    const validation = signUpSchema.safeParse({ name, email, password });
    if (!validation.success) {
      const firstError = validation.error.errors[0];
      let errorMessage = firstError.message;
      if (firstError.path.includes('name')) {
        errorMessage = t('name_min');
      } else if (firstError.path.includes('email')) {
        errorMessage = t('invalid_email');
      } else if (firstError.path.includes('password')) {
        errorMessage = t('password_min');
      }
      setError(errorMessage);
      setLoading(false);
      return;
    }

    try {
      const response = await fetch('/api/auth/signup', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name, email, password }),
      });

      const data = await response.json();

      if (!response.ok) {
        setError(data.error || t('failed_to_create_account'));
        setLoading(false);
        return;
      }

      router.push('/auth/sign-in?registered=true');
    } catch (err) {
      setError(t('auth_error'));
      setLoading(false);
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center bg-muted/50" dir={isRTL ? 'rtl' : 'ltr'}>
      <div className="w-full max-w-md p-8 bg-card rounded-lg border shadow-sm">
        <h1 className="text-2xl font-bold mb-6">{t('sign_up')}</h1>
        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label htmlFor="name" className="block text-sm font-medium mb-1">
              {t('name')}
            </label>
            <input
              id="name"
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="w-full px-3 py-2 border rounded-md"
              required
            />
          </div>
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
            {loading ? t('creating_account') : t('sign_up')}
          </Button>
        </form>
        <p className="mt-4 text-sm text-center text-muted-foreground">
          {t('have_account')}{' '}
          <Link href="/auth/sign-in" className="text-primary hover:underline">
            {t('sign_in')}
          </Link>
        </p>
      </div>
    </div>
  );
}

