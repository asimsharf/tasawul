'use client';

import { useState, useEffect } from 'react';
import { useRouter } from 'next/navigation';
import { useQuery } from '@tanstack/react-query';
import { Button } from '@/components/ui/button';
import { z } from 'zod';
import { useTranslations } from 'next-intl';

const backtestSchema = z.object({
  market: z.enum(['US', 'TADAWUL']),
  symbols: z.array(z.string()).min(1),
  start_date: z.string(),
  end_date: z.string(),
  strategy: z.string(),
  initial_capital: z.number().positive(),
});

export default function NewBacktestPage() {
  const router = useRouter();
  const t = useTranslations('backtests');
  const tCommon = useTranslations('common');
  const tValidation = useTranslations('validation');
  const [market, setMarket] = useState<'US' | 'TADAWUL'>('US');
  const [selectedSymbols, setSelectedSymbols] = useState<string[]>([]);
  const [startDate, setStartDate] = useState('');
  const [endDate, setEndDate] = useState('');
  const [strategy, setStrategy] = useState('trend_v1');
  const [initialCapital, setInitialCapital] = useState('100000');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);

  const { data: symbols, isLoading: symbolsLoading, error: symbolsError } = useQuery<string[]>({
    queryKey: ['symbols', market],
    queryFn: async () => {
      const res = await fetch(`/api/symbols?market=${market}`);
      if (!res.ok) {
        const errorData = await res.json().catch(() => ({ error: 'Failed to fetch symbols' }));
        throw new Error(errorData.error || `HTTP ${res.status}`);
      }
      const data = await res.json();
      // Handle both array of objects and array of strings
      if (Array.isArray(data)) {
        if (data.length > 0 && typeof data[0] === 'object' && 'symbol' in data[0]) {
          return data.map((s: { symbol: string }) => s.symbol);
        }
        return data;
      }
      return [];
    },
    enabled: !!market,
    retry: 1,
  });

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    
    // Prevent submission if symbols are still loading
    if (symbolsLoading) {
      setError(t('wait_for_symbols'));
      return;
    }

    // Check if symbols failed to load
    if (symbolsError) {
      setError(symbolsError instanceof Error ? symbolsError.message : t('symbols_error'));
      return;
    }

    // Check if no symbols are available
    if (!symbols || symbols.length === 0) {
      setError(t('no_symbols'));
      return;
    }

    setLoading(true);

    const validation = backtestSchema.safeParse({
      market,
      symbols: selectedSymbols,
      start_date: startDate,
      end_date: endDate,
      strategy,
      initial_capital: parseFloat(initialCapital),
    });

    if (!validation.success) {
      const firstError = validation.error.errors[0];
      // Map Zod errors to translated messages
      let errorMessage = firstError.message;
      if (firstError.path.includes('symbols')) {
        errorMessage = tValidation('empty_symbols');
      } else if (firstError.path.includes('initial_capital')) {
        errorMessage = tValidation('invalid_capital');
      } else if (firstError.path.includes('start_date') || firstError.path.includes('end_date')) {
        errorMessage = tValidation('invalid_date');
      }
      setError(errorMessage);
      setLoading(false);
      return;
    }

    try {
      const res = await fetch('/api/backtests', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(validation.data),
      });

      const data = await res.json();

      if (!res.ok) {
        // Show detailed error if available, otherwise show generic error
        const errorMsg = data.details || data.error || t('failed_to_create');
        setError(errorMsg);
        setLoading(false);
        return;
      }

      router.push(`/app/backtests/${data.id}`);
    } catch (err) {
      setError(t('create_error'));
      setLoading(false);
    }
  };

  return (
    <div className="max-w-2xl">
      <h1 className="text-3xl font-bold mb-8">{t('new_backtest')}</h1>

      <form onSubmit={handleSubmit} className="space-y-6">
        <div>
          <label className="block text-sm font-medium mb-2">{tCommon('market')}</label>
          <select
            value={market}
            onChange={(e) => {
              setMarket(e.target.value as 'US' | 'TADAWUL');
              setSelectedSymbols([]);
            }}
            className="w-full px-3 py-2 border rounded-md"
          >
            <option value="US">US</option>
            <option value="TADAWUL">TADAWUL</option>
          </select>
        </div>

        <div>
          <label className="block text-sm font-medium mb-2">{t('symbols')}</label>
          {symbolsLoading ? (
            <div className="text-sm text-muted-foreground">{t('loading_symbols')}</div>
          ) : symbolsError ? (
            <div className="text-sm text-destructive bg-destructive/10 p-3 rounded">
              {symbolsError instanceof Error ? symbolsError.message : t('symbols_error')}
            </div>
          ) : symbols && symbols.length > 0 ? (
            <div className="border rounded-md p-3 max-h-48 overflow-y-auto">
              {symbols.map((symbol) => (
                <label key={symbol} className="flex items-center gap-2 py-1">
                  <input
                    type="checkbox"
                    checked={selectedSymbols.includes(symbol)}
                    onChange={(e) => {
                      if (e.target.checked) {
                        setSelectedSymbols([...selectedSymbols, symbol]);
                      } else {
                        setSelectedSymbols(selectedSymbols.filter((s) => s !== symbol));
                      }
                    }}
                  />
                  <span>{symbol}</span>
                </label>
              ))}
            </div>
          ) : (
            <div className="text-sm text-muted-foreground border rounded-md p-3 bg-muted/50">
              {t('no_symbols')}
            </div>
          )}
        </div>

        <div className="grid grid-cols-2 gap-4">
          <div>
            <label className="block text-sm font-medium mb-2">{t('start_date')}</label>
            <input
              type="date"
              value={startDate}
              onChange={(e) => setStartDate(e.target.value)}
              className="w-full px-3 py-2 border rounded-md"
              required
            />
          </div>
          <div>
            <label className="block text-sm font-medium mb-2">{t('end_date')}</label>
            <input
              type="date"
              value={endDate}
              onChange={(e) => setEndDate(e.target.value)}
              className="w-full px-3 py-2 border rounded-md"
              required
            />
          </div>
        </div>

        <div>
          <label className="block text-sm font-medium mb-2">{tCommon('strategy')}</label>
          <select
            value={strategy}
            onChange={(e) => setStrategy(e.target.value)}
            className="w-full px-3 py-2 border rounded-md"
          >
            <option value="trend_v1">{t('strategy_trend_v1')}</option>
          </select>
        </div>

        <div>
          <label className="block text-sm font-medium mb-2">{t('initial_capital')}</label>
          <input
            type="number"
            value={initialCapital}
            onChange={(e) => setInitialCapital(e.target.value)}
            className="w-full px-3 py-2 border rounded-md"
            min="1000"
            step="1000"
            required
          />
        </div>

        {error && (
          <div className="text-sm text-destructive bg-destructive/10 p-3 rounded">
            {error}
          </div>
        )}

        <div className="flex gap-4">
          <Button type="submit" disabled={loading || symbolsLoading || !symbols || symbols.length === 0 || selectedSymbols.length === 0}>
            {loading ? t('creating') : t('create_backtest')}
          </Button>
          <Button
            type="button"
            variant="outline"
            onClick={() => router.back()}
          >
            {tCommon('cancel')}
          </Button>
        </div>
      </form>
    </div>
  );
}

