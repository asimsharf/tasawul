import { prisma } from '@/lib/db';
import { decryptApiKey } from '@/lib/encryption';

export interface RustApiError {
  message: string;
  status: number;
  code?: string;
}

export class RustApiClientError extends Error {
  constructor(
    public status: number,
    public message: string,
    public code?: string
  ) {
    super(message);
    this.name = 'RustApiClientError';
  }
}

interface RustApiClientConfig {
  baseUrl: string;
  apiKey: string;
  requestId?: string;
}

class RustApiClient {
  private baseUrl: string;
  private apiKey: string;
  private requestId?: string;

  constructor(config: RustApiClientConfig) {
    this.baseUrl = config.baseUrl.replace(/\/$/, '');
    this.apiKey = config.apiKey;
    this.requestId = config.requestId;
  }

  private async request<T>(
    endpoint: string,
    options: RequestInit = {}
  ): Promise<T> {
    const url = `${this.baseUrl}${endpoint}`;
    const headers: HeadersInit = {
      'Content-Type': 'application/json',
      'X-API-Key': this.apiKey,
      ...(this.requestId && { 'X-Request-ID': this.requestId }),
      ...options.headers,
    };

    let lastError: Error | null = null;
    const maxRetries = 3; // Total attempts: initial + 2 retries
    const baseDelay = 1000; // 1 second

    for (let attempt = 0; attempt < maxRetries; attempt++) {
      try {
        const response = await fetch(url, {
          ...options,
          headers,
        });

        if (!response.ok) {
          let errorMessage = `HTTP ${response.status}`;
          try {
            const errorData = await response.json();
            errorMessage = errorData.message || errorData.error || errorMessage;
          } catch {
            errorMessage = await response.text().catch(() => errorMessage);
          }

          // Don't retry on 4xx errors (client errors)
          if (response.status >= 400 && response.status < 500) {
            throw new RustApiClientError(response.status, errorMessage);
          }

          // Retry on 5xx errors (502, 503, 504) with max 2 retries
          if (response.status === 502 || response.status === 503 || response.status === 504) {
            if (attempt < 2) {
              // Will retry
              throw new Error(errorMessage);
            }
          }

          // Other 5xx errors or final attempt
          throw new Error(errorMessage);
        }

        // Handle empty responses
        const contentType = response.headers.get('content-type');
        if (!contentType || !contentType.includes('application/json')) {
          const text = await response.text();
          return text as unknown as T;
        }

        return await response.json();
      } catch (error) {
        lastError = error as Error;

        // Don't retry on client errors
        if (error instanceof RustApiClientError) {
          throw error;
        }

        // Don't retry on last attempt
        if (attempt === maxRetries - 1) {
          break;
        }

        // Exponential backoff
        const delay = baseDelay * Math.pow(2, attempt);
        await new Promise((resolve) => setTimeout(resolve, delay));
      }
    }

    throw new RustApiClientError(
      500,
      `Request failed after ${maxRetries} attempts: ${lastError?.message || 'Unknown error'}`
    );
  }

  async getHealth(): Promise<string> {
    return this.request<string>('/health');
  }

  async getMarkets(): Promise<Array<{ market: string; name: string }>> {
    return this.request<Array<{ market: string; name: string }>>('/markets');
  }

  async getSymbols(market: string): Promise<Array<{ symbol: string; market: string; first_ts: string; last_ts: string; rows: number }>> {
    const result = await this.request<{ market: string; items: Array<{ symbol: string; market: string; first_ts: string; last_ts: string; rows: number }>; limit: number; offset: number }>(
      `/symbols?market=${encodeURIComponent(market)}`
    );
    // Return items array or the result itself if it's already an array
    return Array.isArray(result) ? result : (result.items || []);
  }

  async createBacktest(params: {
    market: string;
    symbols: string[];
    start_date: string;
    end_date: string;
    strategy: string;
    initial_capital: number;
    organization_id?: string;
  }): Promise<{
    id: string;
    status: string;
    message: string;
  }> {
    return this.request<{
      id: string;
      status: string;
      message: string;
    }>('/backtests', {
      method: 'POST',
      body: JSON.stringify(params),
    });
  }

  async getBacktest(runId: string): Promise<{
    id: string;
    status: string;
    market: string;
    strategy: string;
    symbols: string[];
    start_date: string;
    end_date: string;
    initial_capital: string;
    final_equity?: string;
    metrics?: any;
    request_payload?: any;
    error_message?: string;
    attempts: number;
    created_at: string;
    completed_at?: string;
  }> {
    return this.request(`/backtests/${runId}`);
  }

  async getReport(runId: string): Promise<string> {
    return this.request<string>(`/reports/${runId}`);
  }

  /**
   * Get trades for a backtest run
   */
  async getTrades(
    externalRunId: string,
    limit: number,
    offset: number
  ): Promise<{
    items: TradeDto[];
    limit: number;
    offset: number;
  }> {
    const params = new URLSearchParams({
      limit: limit.toString(),
      offset: offset.toString(),
    });
    return this.request<{
      items: TradeDto[];
      limit: number;
      offset: number;
    }>(`/backtests/${externalRunId}/trades?${params.toString()}`);
  }

  /**
   * Get equity curve for a backtest run
   */
  async getEquity(externalRunId: string): Promise<{
    items: EquityPointDto[];
  }> {
    const data = await this.request<EquityPointDto[]>(
      `/backtests/${externalRunId}/equity`
    );
    return { items: data };
  }
}

/**
 * Trade DTO from Rust API
 */
export interface TradeDto {
  id: string;
  timestamp: string; // ISO 8601
  symbol: string;
  side: string; // "Buy" | "Sell" or "BUY" | "SELL"
  quantity: number;
  price: number;
  commission: number | null;
  slippage?: number | null;
}

/**
 * Equity point DTO from Rust API
 */
export interface EquityPointDto {
  timestamp: string; // ISO 8601
  equity: number;
  cash: number | null;
  drawdown_pct: number | null;
}

/**
 * Get active API credential for organization and create client
 * Falls back to environment variables in development if no credential is found
 */
export async function getRustApiClient(
  organizationId: string,
  requestId?: string
): Promise<RustApiClient> {
  // Try to get credential from database
  const credential = await prisma.apiCredential.findFirst({
    where: {
      organizationId,
      isActive: true,
    },
    orderBy: {
      createdAt: 'desc',
    },
  });

  if (credential) {
    const encryptionKey = process.env.ENCRYPTION_KEY;
    if (!encryptionKey) {
      throw new Error('ENCRYPTION_KEY environment variable is not set');
    }

    const apiKey = decryptApiKey(credential.encryptedApiKey, encryptionKey);

    return new RustApiClient({
      baseUrl: credential.apiBaseUrl,
      apiKey,
      requestId,
    });
  }

  // Fallback to environment variables for development
  const devApiKey = process.env.DEV_API_KEY;
  const devApiBaseUrl = process.env.DEV_RUST_API_BASE_URL || 'http://localhost:3001';

  if (devApiKey && process.env.NODE_ENV !== 'production') {
    console.warn(
      `[DEV] No API credential found for organization ${organizationId}. Using DEV_API_KEY from environment.`
    );
    return new RustApiClient({
      baseUrl: devApiBaseUrl,
      apiKey: devApiKey,
      requestId,
    });
  }

  throw new Error(
    'No active API credential found for organization. Please create an API credential in Organization Settings, or set DEV_API_KEY environment variable for development.'
  );
}

/**
 * Test API connection
 */
export async function testRustApiConnection(
  baseUrl: string,
  apiKey: string
): Promise<boolean> {
  try {
    const client = new RustApiClient({ baseUrl, apiKey });
    await client.getHealth();
    return true;
  } catch {
    return false;
  }
}

