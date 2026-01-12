'use client';

import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { useTranslations } from 'next-intl';
import { useLocale } from 'next-intl';

interface Run {
  id: string;
  market: string;
  strategy: string;
  createdAt: Date;
  metrics: { metricsJson: any } | null;
}

export function CompareClient({ runs }: { runs: Run[] }) {
  const t = useTranslations('compare');
  const tCommon = useTranslations('common');
  const locale = useLocale();
  const [selected, setSelected] = useState<string[]>([]);

  const selectedRuns = runs.filter((r) => selected.includes(r.id));

  const toggleRun = (id: string) => {
    if (selected.includes(id)) {
      setSelected(selected.filter((s) => s !== id));
    } else if (selected.length < 4) {
      setSelected([...selected, id]);
    }
  };

  return (
    <div>
      <h1 className="text-3xl font-bold mb-8">{t('title')}</h1>

      {runs.length === 0 ? (
        <div className="border rounded-lg p-8 text-center text-muted-foreground">
          {t('no_runs')}
        </div>
      ) : (
        <>
          <div className="mb-6">
            <h2 className="text-lg font-semibold mb-4">{t('select_runs')}</h2>
        <div className="border rounded-lg p-4 max-h-64 overflow-y-auto">
          {runs.map((run) => (
            <label
              key={run.id}
              className="flex items-center gap-2 py-2 cursor-pointer"
            >
              <input
                type="checkbox"
                checked={selected.includes(run.id)}
                onChange={() => toggleRun(run.id)}
                disabled={!selected.includes(run.id) && selected.length >= 4}
              />
              <span>
                {run.market} • {run.strategy} •{' '}
                {new Date(run.createdAt).toLocaleDateString(locale)}
              </span>
            </label>
          ))}
        </div>
      </div>

      {selectedRuns.length > 0 && (
        <div className="border rounded-lg overflow-x-auto">
          <table className="w-full">
            <thead className="bg-muted">
              <tr>
                <th className="px-4 py-3 text-left">{t('metric')}</th>
                {selectedRuns.map((run) => (
                  <th key={run.id} className="px-4 py-3 text-left">
                    {run.market} • {run.strategy}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {selectedRuns[0]?.metrics?.metricsJson && (
                <>
                  <tr className="border-t">
                    <td className="px-4 py-3 font-medium">{t('total_return')}</td>
                    {selectedRuns.map((run) => {
                      const m = run.metrics?.metricsJson as any;
                      return (
                        <td key={run.id} className="px-4 py-3">
                          {((m?.total_return_pct || 0) * 100).toFixed(2)}%
                        </td>
                      );
                    })}
                  </tr>
                  <tr className="border-t">
                    <td className="px-4 py-3 font-medium">{t('cagr')}</td>
                    {selectedRuns.map((run) => {
                      const m = run.metrics?.metricsJson as any;
                      return (
                        <td key={run.id} className="px-4 py-3">
                          {((m?.cagr || 0) * 100).toFixed(2)}%
                        </td>
                      );
                    })}
                  </tr>
                  <tr className="border-t">
                    <td className="px-4 py-3 font-medium">{t('sharpe_ratio')}</td>
                    {selectedRuns.map((run) => {
                      const m = run.metrics?.metricsJson as any;
                      return (
                        <td key={run.id} className="px-4 py-3">
                          {m?.sharpe_ratio ? m.sharpe_ratio.toFixed(2) : t('na')}
                        </td>
                      );
                    })}
                  </tr>
                  <tr className="border-t">
                    <td className="px-4 py-3 font-medium">{t('max_drawdown')}</td>
                    {selectedRuns.map((run) => {
                      const m = run.metrics?.metricsJson as any;
                      return (
                        <td key={run.id} className="px-4 py-3">
                          {((m?.max_drawdown_pct || 0) * 100).toFixed(2)}%
                        </td>
                      );
                    })}
                  </tr>
                  <tr className="border-t">
                    <td className="px-4 py-3 font-medium">{t('win_rate')}</td>
                    {selectedRuns.map((run) => {
                      const m = run.metrics?.metricsJson as any;
                      return (
                        <td key={run.id} className="px-4 py-3">
                          {((m?.win_rate || 0) * 100).toFixed(2)}%
                        </td>
                      );
                    })}
                  </tr>
                  <tr className="border-t">
                    <td className="px-4 py-3 font-medium">{t('total_trades')}</td>
                    {selectedRuns.map((run) => {
                      const m = run.metrics?.metricsJson as any;
                      return (
                        <td key={run.id} className="px-4 py-3">
                          {m?.total_trades || 0}
                        </td>
                      );
                    })}
                  </tr>
                </>
              )}
            </tbody>
          </table>
        </div>
      )}
        </>
      )}
    </div>
  );
}

