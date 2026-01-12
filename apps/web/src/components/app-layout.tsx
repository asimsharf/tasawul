'use client';

import { useSession } from 'next-auth/react';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { Button } from '@/components/ui/button';
import { signOut } from 'next-auth/react';
import { useState, useEffect } from 'react';
import { useQuery } from '@tanstack/react-query';
import { useTranslations, useLocale } from 'next-intl';
import { LanguageSwitcher } from '@/components/language-switcher';
import { Menu, X } from 'lucide-react';
import {
  Sheet,
  SheetContent,
  SheetTrigger,
  SheetClose,
} from '@/components/ui/sheet';
import { useDirection } from '@/components/direction-provider';

interface Organization {
  id: string;
  name: string;
  slug: string;
}

export function AppLayout({ children }: { children: React.ReactNode }) {
  const { data: session } = useSession();
  const pathname = usePathname();
  const locale = useLocale();
  const t = useTranslations('nav');
  const tAuth = useTranslations('auth');
  const [selectedOrgId, setSelectedOrgId] = useState<string | null>(null);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const { isRTL } = useDirection();

  const { data: orgs } = useQuery<Organization[]>({
    queryKey: ['organizations'],
    queryFn: async () => {
      const res = await fetch('/api/organizations');
      if (!res.ok) return [];
      return res.json();
    },
  });

  const { data: currentOrg } = useQuery<Organization>({
    queryKey: ['current-org', selectedOrgId],
    queryFn: async () => {
      if (!selectedOrgId) return null;
      const res = await fetch(`/api/organizations/${selectedOrgId}`);
      if (!res.ok) return null;
      return res.json();
    },
    enabled: !!selectedOrgId,
  });

  useEffect(() => {
    if (orgs && orgs.length > 0 && !selectedOrgId) {
      setSelectedOrgId(orgs[0].id);
    }
  }, [orgs, selectedOrgId]);

  const navItems = [
    { href: '/app', label: t('dashboard') },
    { href: '/app/backtests', label: t('backtests') },
    { href: '/app/backtests/new', label: t('new_backtest') },
    { href: '/app/compare', label: t('compare') },
    { href: '/app/orgs', label: t('organizations') },
    { href: '/app/audit', label: t('audit_log') },
  ];

  return (
    <div className="min-h-screen bg-background">
      {/* Top Navigation Bar */}
      <div className="border-b sticky top-0 z-40 bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60">
        <div className="container mx-auto px-4 py-3">
          <div className="flex items-center justify-between gap-4">
            {/* Left: Logo + Mobile Menu */}
            <div className="flex items-center gap-4">
              {/* Mobile Menu Button */}
              <Sheet open={mobileMenuOpen} onOpenChange={setMobileMenuOpen}>
                <SheetTrigger asChild>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="md:hidden"
                    aria-label="Toggle menu"
                  >
                    <Menu className="h-5 w-5" />
                  </Button>
                </SheetTrigger>
                <SheetContent
                  side={isRTL ? 'right' : 'left'}
                  className="w-64 sm:w-80"
                >
                  <nav className="flex flex-col gap-4 mt-6">
                    {navItems.map((item) => (
                      <SheetClose asChild key={item.href}>
                        <Link
                          href={item.href}
                          className={`text-base px-3 py-2 rounded-md transition-colors ${
                            pathname === item.href
                              ? 'font-semibold bg-accent text-accent-foreground'
                              : 'text-muted-foreground hover:text-foreground hover:bg-accent/50'
                          }`}
                        >
                          {item.label}
                        </Link>
                      </SheetClose>
                    ))}
                  </nav>
                </SheetContent>
              </Sheet>

              {/* Logo */}
              <Link
                href="/app"
                className="font-bold text-lg sm:text-xl whitespace-nowrap"
              >
                {t('trading_platform')}
              </Link>

              {/* Desktop Navigation */}
              <nav className="hidden md:flex items-center gap-1">
                {navItems.map((item) => (
                  <Link
                    key={item.href}
                    href={item.href}
                    className={`text-sm px-3 py-2 rounded-md transition-colors ${
                      pathname === item.href
                        ? 'font-semibold bg-accent text-accent-foreground'
                        : 'text-muted-foreground hover:text-foreground hover:bg-accent/50'
                    }`}
                  >
                    {item.label}
                  </Link>
                ))}
              </nav>
            </div>

            {/* Right: Org Switcher + Language + User + Sign Out */}
            <div className="flex items-center gap-2 sm:gap-4">
              {/* Organization Switcher */}
              {orgs && orgs.length > 0 && (
                <select
                  value={selectedOrgId || ''}
                  onChange={(e) => setSelectedOrgId(e.target.value)}
                  className="hidden sm:block px-3 py-1.5 border rounded-md text-sm bg-background text-foreground"
                >
                  {orgs.map((org) => (
                    <option key={org.id} value={org.id}>
                      {org.name}
                    </option>
                  ))}
                </select>
              )}

              {/* Language Switcher */}
              <div className="hidden sm:block">
                <LanguageSwitcher />
              </div>

              {/* User Email (Desktop only) */}
              <span className="hidden lg:block text-sm text-muted-foreground truncate max-w-[120px]">
                {session?.user?.email}
              </span>

              {/* Sign Out Button */}
              <Button
                variant="ghost"
                size="sm"
                onClick={() => signOut({ callbackUrl: '/' })}
                className="whitespace-nowrap"
              >
                <span className="hidden sm:inline">{tAuth('sign_out')}</span>
                <span className="sm:hidden">
                  <X className="h-4 w-4" />
                </span>
              </Button>
            </div>
          </div>
        </div>
      </div>

      {/* Main Content */}
      <div className="container mx-auto px-4 py-4 sm:py-6 md:py-8">
        {children}
      </div>
    </div>
  );
}

