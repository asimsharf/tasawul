# Trading Platform API Endpoints

This document describes the REST API endpoints for the Trading Platform backend.

## Base URL

```
http://localhost:3001
```

## Authentication

Most endpoints require an API key via the `X-API-Key` header. Public endpoints are marked below.

## Endpoints

### Public Endpoints

#### GET /health
Health check endpoint.

**Response:**
```
OK
```

**Example:**
```bash
curl http://localhost:3001/health
```

#### GET /metrics
Prometheus metrics endpoint.

**Response:**
Prometheus-formatted metrics

**Example:**
```bash
curl http://localhost:3001/metrics
```

#### GET /markets
List available markets.

**Response:**
```json
[
  {
    "market": "US",
    "name": "United States"
  },
  {
    "market": "TADAWUL",
    "name": "Saudi Tadawul"
  }
]
```

**Example:**
```bash
curl http://localhost:3001/markets
```

### Protected Endpoints (Require X-API-Key)

#### GET /symbols
List symbols for a market with search and pagination.

**Query Parameters:**
- `market` (required): Market identifier (US or TADAWUL)
- `search` (optional): Search term to filter symbols (case-insensitive)
- `limit` (optional, default: 50, max: 100): Number of results per page
- `offset` (optional, default: 0): Pagination offset

**Response:**
```json
{
  "market": "US",
  "items": [
    {
      "symbol": "AAPL",
      "market": "US",
      "first_ts": "2023-01-01T00:00:00Z",
      "last_ts": "2023-12-31T23:59:59Z",
      "rows": 252
    }
  ],
  "limit": 50,
  "offset": 0
}
```

**Example:**
```bash
curl -H "X-API-Key: your-api-key" \
  "http://localhost:3001/symbols?market=US&search=AAP&limit=50&offset=0"
```

#### POST /backtests
Create a new backtest job.

**Request Body:**
```json
{
  "market": "US",
  "symbols": ["AAPL", "MSFT"],
  "start_date": "2023-01-01",
  "end_date": "2023-12-31",
  "strategy": "trend_v1",
  "initial_capital": 100000.0
}
```

**Response (202 Accepted):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "queued",
  "message": "Backtest queued successfully. Use GET /backtests/550e8400-e29b-41d4-a716-446655440000 to check status."
}
```

**Example:**
```bash
curl -X POST -H "X-API-Key: your-api-key" \
  -H "Content-Type: application/json" \
  -d '{
    "market": "US",
    "symbols": ["AAPL"],
    "start_date": "2023-01-01",
    "end_date": "2023-12-31",
    "strategy": "trend_v1",
    "initial_capital": 100000.0
  }' \
  http://localhost:3001/backtests
```

#### GET /backtests
List backtest runs with filters and pagination.

**Query Parameters:**
- `status` (optional): Filter by status (queued, running, completed, failed)
- `market` (optional): Filter by market (US or TADAWUL)
- `start_date_from` (optional): Filter runs created after this date (ISO 8601)
- `start_date_to` (optional): Filter runs created before this date (ISO 8601)
- `limit` (optional, default: 50, max: 100): Number of results per page
- `offset` (optional, default: 0): Pagination offset

**Response:**
```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "market": "US",
    "strategy": "trend_v1",
    "symbols": ["AAPL"],
    "start_date": "2023-01-01T00:00:00Z",
    "end_date": "2023-12-31T23:59:59Z",
    "initial_capital": "100000",
    "status": "completed",
    "created_at": "2024-01-15T10:30:00Z",
    "updated_at": "2024-01-15T10:32:15Z",
    "completed_at": "2024-01-15T10:32:15Z"
  }
]
```

**Example:**
```bash
curl -H "X-API-Key: your-api-key" \
  "http://localhost:3001/backtests?status=completed&market=US&limit=50&offset=0"
```

#### GET /backtests/:id
Get detailed information about a specific backtest run.

**Response:**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "completed",
  "market": "US",
  "strategy": "trend_v1",
  "symbols": ["AAPL"],
  "start_date": "2023-01-01T00:00:00Z",
  "end_date": "2023-12-31T23:59:59Z",
  "initial_capital": "100000",
  "final_equity": "105234.56",
  "metrics": {
    "total_return_pct": 0.0523,
    "cagr": 0.0523,
    "sharpe_ratio": 1.23,
    "max_drawdown_pct": 0.08,
    "win_rate": 0.55,
    "total_trades": 42
  },
  "request_payload": {
    "market": "US",
    "symbols": ["AAPL"],
    "start_date": "2023-01-01",
    "end_date": "2023-12-31",
    "strategy": "trend_v1",
    "initial_capital": 100000.0
  },
  "error_message": null,
  "attempts": 1,
  "created_at": "2024-01-15T10:30:00Z",
  "started_at": "2024-01-15T10:30:05Z",
  "completed_at": "2024-01-15T10:32:15Z"
}
```

**Example:**
```bash
curl -H "X-API-Key: your-api-key" \
  http://localhost:3001/backtests/550e8400-e29b-41d4-a716-446655440000
```

#### GET /backtests/:id/trades
Get trades for a specific backtest run with pagination.

**Query Parameters:**
- `limit` (optional, default: 50, max: 1000): Number of results per page
- `offset` (optional, default: 0): Pagination offset

**Response:**
```json
[
  {
    "id": "660e8400-e29b-41d4-a716-446655440001",
    "order_id": "770e8400-e29b-41d4-a716-446655440002",
    "symbol": "AAPL",
    "market": "US",
    "side": "Buy",
    "quantity": "100",
    "price": "150.25",
    "commission": "1.50",
    "timestamp": "2023-01-15T14:30:00Z"
  }
]
```

**Example:**
```bash
curl -H "X-API-Key: your-api-key" \
  "http://localhost:3001/backtests/550e8400-e29b-41d4-a716-446655440000/trades?limit=500&offset=0"
```

#### GET /backtests/:id/equity
Get equity curve for a specific backtest run.

**Response:**
```json
[
  {
    "timestamp": "2023-01-01T16:00:00Z",
    "equity": "100000.00",
    "cash": "85000.00",
    "drawdown_pct": "0.00"
  },
  {
    "timestamp": "2023-01-02T16:00:00Z",
    "equity": "100500.00",
    "cash": "85000.00",
    "drawdown_pct": "0.00"
  }
]
```

**Example:**
```bash
curl -H "X-API-Key: your-api-key" \
  http://localhost:3001/backtests/550e8400-e29b-41d4-a716-446655440000/equity
```

#### GET /reports/:id
Get HTML report for a completed backtest run.

**Response:**
HTML content (Content-Type: text/html)

**Example:**
```bash
curl -H "X-API-Key: your-api-key" \
  http://localhost:3001/reports/550e8400-e29b-41d4-a716-446655440000
```

## Error Responses

All endpoints may return the following error codes:

- `400 Bad Request`: Invalid request parameters
- `401 Unauthorized`: Missing or invalid API key
- `404 Not Found`: Resource not found
- `429 Too Many Requests`: Rate limit exceeded
- `500 Internal Server Error`: Server error

Error response format:
```json
{
  "error": "Error message"
}
```

## Rate Limiting

Rate limiting is enforced per API key:
- 100 requests per 60 seconds
- Exceeded requests return `429 Too Many Requests`

## Request ID

All responses include an `X-Request-ID` header for tracing purposes.

