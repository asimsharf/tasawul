'use client';

import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useRouter } from 'next/navigation';
import { useTranslations, useLocale } from 'next-intl';
import { useDirection } from '@/components/direction-provider';

interface Org {
  id: string;
  name: string;
  slug: string;
  role: string;
}

export function OrganizationsClient({ initialOrgs }: { initialOrgs: Org[] }) {
  const router = useRouter();
  const t = useTranslations('organizations');
  const tCommon = useTranslations('common');
  const { isRTL } = useDirection();
  const [orgs, setOrgs] = useState(initialOrgs);
  const [showCreate, setShowCreate] = useState(false);
  const [name, setName] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    setLoading(true);

    try {
      const res = await fetch('/api/organizations', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name }),
      });

      const data = await res.json();

      if (!res.ok) {
        setError(data.error || t('failed_to_create'));
        setLoading(false);
        return;
      }

      setOrgs([...orgs, data]);
      setName('');
      setShowCreate(false);
      router.refresh();
    } catch (err) {
      setError(t('create_error'));
      setLoading(false);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
        <h1 className="text-2xl sm:text-3xl font-bold">{t('title')}</h1>
        <Button onClick={() => setShowCreate(!showCreate)} size="sm" className="w-full sm:w-auto">
          {t('create_organization')}
        </Button>
      </div>

      {showCreate && (
        <div className="p-4 sm:p-6 border rounded-lg">
          <form onSubmit={handleCreate} className="space-y-4">
            <div>
              <label className="block text-sm font-medium mb-2 text-start">
                {t('name')}
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="w-full px-3 py-2 border rounded-md text-start"
                required
              />
            </div>
            {error && (
              <div className="text-sm text-destructive">{error}</div>
            )}
            <div
              className={`flex flex-col sm:flex-row gap-2 ${
                isRTL ? 'sm:flex-row-reverse' : ''
              }`}
            >
              <Button type="submit" disabled={loading} className="w-full sm:w-auto">
                {loading ? t('creating') : tCommon('create')}
              </Button>
              <Button
                type="button"
                variant="outline"
                onClick={() => {
                  setShowCreate(false);
                  setName('');
                  setError('');
                }}
                className="w-full sm:w-auto"
              >
                {tCommon('cancel')}
              </Button>
            </div>
          </form>
        </div>
      )}

      {orgs.length === 0 ? (
        <div className="border rounded-lg p-8 text-center text-muted-foreground">
          {t('no_organizations')}
        </div>
      ) : (
        <div className="grid gap-4">
          {orgs.map((org) => (
            <div key={org.id} className="p-4 sm:p-6 border rounded-lg">
              <div
                className={`flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 ${
                  isRTL ? 'sm:flex-row-reverse' : ''
                }`}
              >
                <div className="flex-1 min-w-0">
                  <h3 className="font-semibold text-lg">{org.name}</h3>
                  <p className="text-sm text-muted-foreground mt-1">
                    {t('slug')}: {org.slug} • {t('role')}: {org.role}
                  </p>
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => router.push(`/app/orgs/${org.slug}/settings`)}
                  className="w-full sm:w-auto whitespace-nowrap"
                >
                  {t('settings_link')}
                </Button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

