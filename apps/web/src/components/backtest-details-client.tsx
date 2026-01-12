'use client';

import { useState, useEffect } from 'react';
import { useQuery } from '@tanstack/react-query';
import { useSearchParams, useRouter } from 'next/navigation';
import { useTranslations, useLocale } from 'next-intl';
import { Button } from '@/components/ui/button';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  Legend,
  ResponsiveContainer,
} from 'recharts';
import { BacktestMetric } from '@prisma/client';
import { TradesTableClient } from '@/components/trades-table-client';

// Type for run with serialized initialCapital (number instead of Decimal)
type BacktestRunSerialized = Omit<
  import('@prisma/client').BacktestRun,
  'initialCapital'
> & {
  initialCapital: number;
};

interface BacktestDetailsClientProps {
  run: BacktestRunSerialized & { metrics: BacktestMetric | null };
}

export function BacktestDetailsClient({ run: initialRun }: BacktestDetailsClientProps) {
  const [run, setRun] = useState(initialRun);
  const t = useTranslations('backtests.details');
  const tCommon = useTranslations('common');
  const tBacktestStatus = useTranslations('backtest.status');
  const locale = useLocale();
  const isRTL = locale === 'ar';
  const router = useRouter();
  const searchParams = useSearchParams();

  // Get active tab from URL or default to 'metrics'
  const activeTab = searchParams.get('tab') || 'metrics';

  // Poll for status updates if queued or running
  const shouldPoll = run.status === 'queued' || run.status === 'running';

  const { data: updatedRun } = useQuery({
    queryKey: ['backtest', run.id],
    queryFn: async () => {
      const res = await fetch(`/api/backtests/${run.id}`);
      if (!res.ok) return null;
      return res.json();
    },
    enabled: shouldPoll,
    refetchInterval: shouldPoll ? 5000 : false,
  });

  useEffect(() => {
    if (updatedRun) {
      setRun(updatedRun);
    }
  }, [updatedRun]);

  const handleRefresh = async () => {
    try {
      const res = await fetch(`/api/backtests/${run.id}/refresh`, {
        method: 'POST',
      });
      if (res.ok) {
        const data = await res.json();
        // Ensure metrics are included
        if (data && !data.metrics) {
          // If metrics are missing, fetch the full run with metrics
          const fullRes = await fetch(`/api/backtests/${run.id}`);
          if (fullRes.ok) {
            const fullData = await fullRes.json();
            setRun(fullData);
            return;
          }
        }
        setRun(data);
      }
    } catch (error) {
      console.error('Error refreshing backtest:', error);
    }
  };

  const handleTabChange = (value: string) => {
    const params = new URLSearchParams(searchParams.toString());
    params.set('tab', value);
    router.push(`?${params.toString()}`, { scroll: false });
  };

  const metrics = run.metrics?.metricsJson as any;

  return (
    <div className="space-y-6" dir={isRTL ? 'rtl' : 'ltr'}>
      <div className={`flex justify-between items-center ${isRTL ? 'flex-row-reverse' : ''}`}>
        <h1 className="text-3xl font-bold">{t('title')}</h1>
        <div className={`flex gap-2 ${isRTL ? 'flex-row-reverse' : ''}`}>
          <Button variant="outline" onClick={handleRefresh}>
            {t('refresh')}
          </Button>
        </div>
      </div>

      <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
        <div className="p-4 border rounded-lg">
          <div className="text-sm text-muted-foreground">{tCommon('status')}</div>
          <div className="text-xl font-semibold">
            <span
              className={`px-2 py-1 rounded text-xs ${
                run.status === 'completed'
                  ? 'bg-green-100 text-green-800'
                  : run.status === 'failed'
                  ? 'bg-red-100 text-red-800'
                  : run.status === 'running'
                  ? 'bg-blue-100 text-blue-800'
                  : 'bg-gray-100 text-gray-800'
              }`}
            >
              {tBacktestStatus(run.status)}
            </span>
          </div>
        </div>
        <div className="p-4 border rounded-lg">
          <div className="text-sm text-muted-foreground">{tCommon('market')}</div>
          <div className="text-xl font-semibold">{run.market}</div>
        </div>
        <div className="p-4 border rounded-lg">
          <div className="text-sm text-muted-foreground">{tCommon('strategy')}</div>
          <div className="text-xl font-semibold">{run.strategy}</div>
        </div>
        <div className="p-4 border rounded-lg">
          <div className="text-sm text-muted-foreground">{tCommon('initial_capital')}</div>
          <div className="text-xl font-semibold">
            ${run.initialCapital.toLocaleString()}
          </div>
        </div>
      </div>

      {run.status === 'failed' && run.errorMessage && (
        <div className="p-4 bg-destructive/10 border border-destructive rounded-lg">
          <div className="font-semibold text-destructive">{tCommon('error')}</div>
          <div className="text-sm mt-1">{run.errorMessage}</div>
        </div>
      )}

      {run.status === 'completed' && (
        <Tabs value={activeTab} onValueChange={handleTabChange} className="w-full">
          <TabsList className={`grid w-full grid-cols-4 ${isRTL ? 'flex-row-reverse' : ''}`}>
            <TabsTrigger value="metrics">{t('tabs.metrics')}</TabsTrigger>
            <TabsTrigger value="equity">{t('tabs.equity')}</TabsTrigger>
            <TabsTrigger value="trades">{t('tabs.trades')}</TabsTrigger>
            <TabsTrigger value="report">{t('tabs.report')}</TabsTrigger>
          </TabsList>

          <TabsContent value="metrics" className="mt-6">
            {metrics ? (
              <div>
                <h2 className="text-2xl font-semibold mb-4">{t('tabs.metrics')}</h2>
                <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                  <div className="p-4 border rounded-lg">
                    <div className="text-sm text-muted-foreground">{tCommon('total_return')}</div>
                    <div className="text-2xl font-bold">
                      {((metrics.total_return_pct || 0) * 100).toFixed(2)}%
                    </div>
                  </div>
                  <div className="p-4 border rounded-lg">
                    <div className="text-sm text-muted-foreground">{tCommon('cagr')}</div>
                    <div className="text-2xl font-bold">
                      {((metrics.cagr || 0) * 100).toFixed(2)}%
                    </div>
                  </div>
                  <div className="p-4 border rounded-lg">
                    <div className="text-sm text-muted-foreground">{tCommon('sharpe_ratio')}</div>
                    <div className="text-2xl font-bold">
                      {metrics.sharpe_ratio ? metrics.sharpe_ratio.toFixed(2) : tCommon('na')}
                    </div>
                  </div>
                  <div className="p-4 border rounded-lg">
                    <div className="text-sm text-muted-foreground">{tCommon('max_drawdown')}</div>
                    <div className="text-2xl font-bold">
                      {((metrics.max_drawdown_pct || 0) * 100).toFixed(2)}%
                    </div>
                  </div>
                  <div className="p-4 border rounded-lg">
                    <div className="text-sm text-muted-foreground">{tCommon('win_rate')}</div>
                    <div className="text-2xl font-bold">
                      {((metrics.win_rate || 0) * 100).toFixed(2)}%
                    </div>
                  </div>
                  <div className="p-4 border rounded-lg">
                    <div className="text-sm text-muted-foreground">{tCommon('total_trades')}</div>
                    <div className="text-2xl font-bold">{metrics.total_trades || 0}</div>
                  </div>
                </div>
              </div>
            ) : (
              <div className="p-8 text-center text-muted-foreground">
                {t('tabs.metrics')} {tCommon('not_available')}
              </div>
            )}
          </TabsContent>

          <TabsContent value="equity" className="mt-6">
            {run.externalRunId ? (
              <EquityTab runId={run.id} externalRunId={run.externalRunId} />
            ) : (
              <div className="p-8 text-center text-muted-foreground">
                {t('tabs.equity')} {tCommon('not_available')}
              </div>
            )}
          </TabsContent>

          <TabsContent value="trades" className="mt-6">
            {run.externalRunId ? (
              <TradesTableClient runId={run.id} externalRunId={run.externalRunId} />
            ) : (
              <div className="p-8 text-center text-muted-foreground">
                {t('tabs.trades')} {tCommon('not_available')}
              </div>
            )}
          </TabsContent>

          <TabsContent value="report" className="mt-6">
            {run.externalRunId ? (
              <ReportViewer runId={run.externalRunId} />
            ) : (
              <div className="p-8 text-center text-muted-foreground">
                {t('tabs.report')} {tCommon('not_available')}
              </div>
            )}
          </TabsContent>
        </Tabs>
      )}

      {run.status !== 'completed' && (
        <div className="p-8 text-center text-muted-foreground">
          {run.status === 'failed' && run.errorMessage
            ? run.errorMessage
            : `${tCommon('status')}: ${tBacktestStatus(run.status)}`}
        </div>
      )}

      {shouldPoll && (
        <div className="text-sm text-muted-foreground">
          {tCommon('polling')}... {tCommon('status')}: {tBacktestStatus(run.status)}
        </div>
      )}
    </div>
  );
}

function EquityTab({ runId, externalRunId }: { runId: string; externalRunId: string | null }) {
  const t = useTranslations('backtests.details.equity');
  const tCommon = useTranslations('common');
  const locale = useLocale();
  const isRTL = locale === 'ar';
  const [showDrawdown, setShowDrawdown] = useState(false);

  const { data, isLoading, error } = useQuery({
    queryKey: ['equity', runId],
    queryFn: async () => {
      const res = await fetch(`/api/backtests/${runId}/equity`);
      if (!res.ok) {
        const errorData = await res.json().catch(() => ({ error: 'Failed to fetch equity curve' }));
        throw new Error(errorData.error || `HTTP ${res.status}`);
      }
      const data = await res.json();
      return data.items || [];
    },
    enabled: !!externalRunId,
  });

  if (isLoading) {
    return (
      <div className="p-8 text-center text-muted-foreground">
        <div className="animate-pulse space-y-4">
          <div className="h-64 bg-muted rounded"></div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="p-4 bg-destructive/10 border border-destructive rounded-lg">
        <div className="font-semibold text-destructive">{t('error')}</div>
        <div className="text-sm mt-1">
          {error instanceof Error ? error.message : 'Unknown error'}
        </div>
      </div>
    );
  }

  if (!data || data.length === 0) {
    return <div className="p-8 text-center text-muted-foreground">{t('empty')}</div>;
  }

  // Format data for Recharts
  const chartData = data.map((point: any) => ({
    timestamp: new Date(point.timestamp).getTime(),
    date: new Date(point.timestamp).toLocaleDateString(locale, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    }),
    equity: point.equity,
    drawdown: point.drawdown_pct ? point.drawdown_pct * 100 : null,
  }));

  return (
    <div className="space-y-4">
      <div className={`flex justify-between items-center ${isRTL ? 'flex-row-reverse' : ''}`}>
        <h2 className="text-2xl font-semibold">{t('title')}</h2>
        {data.some((p: any) => p.drawdown_pct !== null) && (
          <Button
            variant="outline"
            size="sm"
            onClick={() => setShowDrawdown(!showDrawdown)}
          >
            {showDrawdown ? t('hide_drawdown') : t('show_drawdown')}
          </Button>
        )}
      </div>

      <ResponsiveContainer width="100%" height={300} className="min-h-[300px] sm:h-[400px]">
        <LineChart data={chartData} margin={{ top: 5, right: 30, left: 20, bottom: 5 }}>
          <CartesianGrid strokeDasharray="3 3" />
          <XAxis
            dataKey="timestamp"
            type="number"
            scale="time"
            domain={['dataMin', 'dataMax']}
            tickFormatter={(value) => {
              return new Date(value).toLocaleDateString(locale, {
                month: 'short',
                day: 'numeric',
              });
            }}
          />
          <YAxis
            yAxisId="equity"
            orientation={isRTL ? 'right' : 'left'}
            tickFormatter={(value) => {
              return new Intl.NumberFormat(locale, {
                style: 'currency',
                currency: 'USD',
                minimumFractionDigits: 0,
                maximumFractionDigits: 0,
              }).format(value);
            }}
          />
          {showDrawdown && (
            <YAxis
              yAxisId="drawdown"
              orientation={isRTL ? 'left' : 'right'}
              tickFormatter={(value) => `${value.toFixed(1)}%`}
            />
          )}
          <Tooltip
            formatter={(value: any, name: string) => {
              if (name === 'equity') {
                return new Intl.NumberFormat(locale, {
                  style: 'currency',
                  currency: 'USD',
                }).format(value);
              }
              return `${value.toFixed(2)}%`;
            }}
            labelFormatter={(value) => {
              return new Date(value).toLocaleString(locale);
            }}
          />
          <Legend />
          <Line
            yAxisId="equity"
            type="monotone"
            dataKey="equity"
            stroke="#8884d8"
            strokeWidth={2}
            name={t('equity_label')}
            dot={false}
          />
          {showDrawdown && (
            <Line
              yAxisId="drawdown"
              type="monotone"
              dataKey="drawdown"
              stroke="#82ca9d"
              strokeWidth={2}
              name={t('drawdown_label')}
              dot={false}
            />
          )}
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}


function ReportViewer({ runId }: { runId: string }) {
  const t = useTranslations('backtests.details');
  const tCommon = useTranslations('common');
  const locale = useLocale();

  const { data: html, isLoading, error } = useQuery({
    queryKey: ['report', runId],
    queryFn: async () => {
      const res = await fetch(`/api/reports/${runId}`);
      if (!res.ok) {
        const errorData = await res.json().catch(() => ({ error: 'Failed to fetch report' }));
        throw new Error(errorData.error || `HTTP ${res.status}`);
      }
      return res.text();
    },
    enabled: !!runId,
  });

  if (isLoading) {
    return <div className="p-4 text-center text-muted-foreground">{tCommon('loading')}</div>;
  }

  if (error) {
    return (
      <div className="p-4 bg-destructive/10 border border-destructive rounded-lg">
        <div className="font-semibold text-destructive">{tCommon('error')}</div>
        <div className="text-sm mt-1">{error instanceof Error ? error.message : 'Unknown error'}</div>
      </div>
    );
  }

  if (!html) {
    return <div className="p-4 text-muted-foreground">{t('tabs.report')} {tCommon('not_available')}</div>;
  }

  return (
    <div className="border rounded-lg p-4 overflow-auto" dir={locale === 'ar' ? 'rtl' : 'ltr'}>
      <div dangerouslySetInnerHTML={{ __html: html }} />
    </div>
  );
}
