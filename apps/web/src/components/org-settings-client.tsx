'use client';

import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ResponsiveTable, Column } from '@/components/responsive-table';
import { useTranslations, useLocale } from 'next-intl';
import { useDirection } from '@/components/direction-provider';
import { formatDate } from '@/lib/format';
import { z } from 'zod';

const apiCredentialSchema = z.object({
  label: z.string().min(1),
  apiBaseUrl: z.string().url(),
  apiKey: z.string().min(1),
});

interface Membership {
  id: string;
  role: string;
  user: {
    email: string;
  };
}

interface ApiCredential {
  id: string;
  label: string;
  apiBaseUrl: string;
  keyHint: string;
  isActive: boolean;
  createdAt: Date | string;
}

interface OrgSettingsClientProps {
  org: {
    id: string;
    name: string;
    slug: string;
    memberships: Membership[];
    apiCredentials: ApiCredential[];
  };
}

export function OrgSettingsClient({ org }: OrgSettingsClientProps) {
  const t = useTranslations('organizations.settings');
  const tCommon = useTranslations('common');
  const locale = useLocale() as 'ar' | 'en';
  const { isRTL } = useDirection();
  const [activeTab, setActiveTab] = useState('general');
  const [credentialLabel, setCredentialLabel] = useState('');
  const [credentialUrl, setCredentialUrl] = useState(
    process.env.NEXT_PUBLIC_DEFAULT_RUST_API_BASE_URL || 'http://localhost:3001'
  );
  const [credentialKey, setCredentialKey] = useState('');
  const [testing, setTesting] = useState(false);
  const [error, setError] = useState('');

  const handleTestConnection = async () => {
    setTesting(true);
    setError('');

    const validation = apiCredentialSchema.safeParse({
      label: 'Test',
      apiBaseUrl: credentialUrl,
      apiKey: credentialKey,
    });

    if (!validation.success) {
      setError(validation.error.errors[0].message);
      setTesting(false);
      return;
    }

    try {
      const res = await fetch('/api/credentials/test', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          apiBaseUrl: credentialUrl,
          apiKey: credentialKey,
        }),
      });

      if (res.ok) {
        setError('');
        alert(t('connection_success'));
      } else {
        const data = await res.json();
        setError(data.error || t('connection_failed'));
      }
    } catch (err) {
      setError(t('connection_failed'));
    } finally {
      setTesting(false);
    }
  };

  const handleCreateCredential = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');

    const validation = apiCredentialSchema.safeParse({
      label: credentialLabel,
      apiBaseUrl: credentialUrl,
      apiKey: credentialKey,
    });

    if (!validation.success) {
      setError(validation.error.errors[0].message);
      return;
    }

    try {
      const res = await fetch('/api/credentials', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          organizationId: org.id,
          ...validation.data,
        }),
      });

      const data = await res.json();

      if (!res.ok) {
        setError(data.error || t('create_failed'));
        return;
      }

      // Reset form
      setCredentialLabel('');
      setCredentialKey('');
      setError('');
      window.location.reload();
    } catch (err) {
      setError(tCommon('error'));
    }
  };

  const memberColumns: Column<Membership>[] = [
    {
      key: 'email',
      header: tCommon('email'),
      accessor: (row) => row.user.email,
      mobileLabel: tCommon('email'),
    },
    {
      key: 'role',
      header: tCommon('role'),
      accessor: (row) => row.role,
      mobileLabel: tCommon('role'),
    },
  ];

  return (
    <div className="space-y-6">
      <h1 className="text-2xl sm:text-3xl font-bold">{t('title')}</h1>

      <Tabs value={activeTab} onValueChange={setActiveTab}>
        <TabsList className="w-full sm:w-auto">
          <TabsTrigger value="general">{t('tabs.general')}</TabsTrigger>
          <TabsTrigger value="members">{t('tabs.members')}</TabsTrigger>
          <TabsTrigger value="credentials">{t('tabs.credentials')}</TabsTrigger>
        </TabsList>

        <TabsContent value="general" className="mt-6">
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium mb-2 text-start">
                {t('fields.name')}
              </label>
              <div className="px-3 py-2 border rounded-md bg-muted">
                {org.name}
              </div>
            </div>
            <div>
              <label className="block text-sm font-medium mb-2 text-start">
                {t('fields.slug')}
              </label>
              <div className="px-3 py-2 border rounded-md bg-muted">
                {org.slug}
              </div>
            </div>
          </div>
        </TabsContent>

        <TabsContent value="members" className="mt-6">
          <div className="space-y-4">
            <h3 className="text-lg sm:text-xl font-semibold">{t('tabs.members')}</h3>
            {org.memberships.length === 0 ? (
              <div className="border rounded-lg p-8 text-center text-muted-foreground">
                {t('no_members')}
              </div>
            ) : (
              <ResponsiveTable
                columns={memberColumns}
                data={org.memberships}
                mobileLayout="card"
                emptyMessage={t('no_members')}
              />
            )}
          </div>
        </TabsContent>

        <TabsContent value="credentials" className="mt-6">
          <div className="space-y-6">
            <div>
              <h3 className="text-lg sm:text-xl font-semibold mb-4">
                {t('existing_credentials')}
              </h3>
              {org.apiCredentials.length === 0 ? (
                <div className="border rounded-lg p-8 text-center text-muted-foreground">
                  {t('no_credentials')}
                </div>
              ) : (
                <div className="space-y-2">
                  {org.apiCredentials.map((cred: ApiCredential) => (
                    <div
                      key={cred.id}
                      className={`p-4 border rounded-lg flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 ${
                        isRTL ? 'sm:flex-row-reverse' : ''
                      }`}
                    >
                      <div className="flex-1 min-w-0">
                        <div className="font-medium">{cred.label}</div>
                        <div className="text-sm text-muted-foreground truncate">
                          {cred.apiBaseUrl} • {t('key_hint')}: ****{cred.keyHint}
                        </div>
                        <div className="text-xs text-muted-foreground">
                          {cred.isActive ? t('active') : t('inactive')} • {t('created')}{' '}
                          {formatDate(cred.createdAt, locale)}
                        </div>
                      </div>
                      <Button variant="outline" size="sm" className="whitespace-nowrap">
                        {t('rotate')}
                      </Button>
                    </div>
                  ))}
                </div>
              )}
            </div>

            <div className="border-t pt-6">
              <h3 className="text-lg sm:text-xl font-semibold mb-4">
                {t('add_new_credential')}
              </h3>
              <form onSubmit={handleCreateCredential} className="space-y-4">
                <div>
                  <label className="block text-sm font-medium mb-2 text-start">
                    {t('fields.label')}
                  </label>
                  <input
                    type="text"
                    value={credentialLabel}
                    onChange={(e) => setCredentialLabel(e.target.value)}
                    className="w-full px-3 py-2 border rounded-md text-start"
                    placeholder={t('fields.label_placeholder')}
                    required
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium mb-2 text-start">
                    {t('fields.api_base_url')}
                  </label>
                  <input
                    type="url"
                    value={credentialUrl}
                    onChange={(e) => setCredentialUrl(e.target.value)}
                    className="w-full px-3 py-2 border rounded-md text-start"
                    required
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium mb-2 text-start">
                    {t('fields.api_key')}
                  </label>
                  <input
                    type="password"
                    value={credentialKey}
                    onChange={(e) => setCredentialKey(e.target.value)}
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
                  <Button
                    type="button"
                    variant="outline"
                    onClick={handleTestConnection}
                    disabled={testing}
                    className="w-full sm:w-auto"
                  >
                    {testing ? t('testing') : t('test_connection')}
                  </Button>
                  <Button type="submit" className="w-full sm:w-auto">
                    {t('create_credential')}
                  </Button>
                </div>
              </form>
            </div>
          </div>
        </TabsContent>
      </Tabs>
    </div>
  );
}

