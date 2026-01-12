# Accessing Swagger/OpenAPI Documentation

## Swagger UI Endpoints

The Trading Platform API includes interactive Swagger documentation:

- **Swagger UI**: `http://localhost:3001/docs`
- **OpenAPI JSON**: `http://localhost:3001/api-doc/openapi.json`

## Access Control

By default, Swagger documentation is **protected** and requires API key authentication.

### Option 1: Access with API Key (Recommended)

1. **Create an API key** (if you don't have one):
   ```bash
   cargo run --bin trading-cli -- create-api-key --label "swagger-test"
   ```

2. **Access Swagger UI**:
   - Open `http://localhost:3001/docs` in your browser
   - You'll be prompted for authentication
   - Click the "Authorize" button (lock icon) at the top
   - Enter your API key in the `X-API-Key` field
   - Click "Authorize"

3. **Test endpoints directly in Swagger**:
   - All endpoints are now accessible
   - You can test them directly from the UI
   - The API key will be automatically included in requests

### Option 2: Make Docs Public (Development Only)

For development convenience, you can make the docs public:

1. **Set environment variable**:
   ```bash
   export DOCS_PUBLIC=true
   ```

2. **Restart the API server**:
   ```bash
   cargo run --bin trading-api
   ```

3. **Access without authentication**:
   - Open `http://localhost:3001/docs`
   - No API key required

⚠️ **Warning**: Only use `DOCS_PUBLIC=true` in development. Never enable this in production.

## Using Swagger UI

### Testing Endpoints

1. **Find an endpoint** in the Swagger UI (e.g., `GET /markets`)

2. **Click "Try it out"**

3. **Fill in parameters** (if any)

4. **Click "Execute"**

5. **View the response**:
   - Status code
   - Response body
   - Response headers (including `X-Request-ID`)

### Authentication in Swagger

- Once you authorize with your API key, it's stored in the browser session
- All subsequent requests will include the `X-API-Key` header automatically
- You can revoke authorization by clicking "Authorize" again and clearing the key

### Example: Testing `/markets` Endpoint

1. Navigate to `GET /markets` in Swagger UI
2. Click "Try it out"
3. Click "Execute"
4. You should see a response like:
   ```json
   [
     {
       "market": "US",
       "name": "United States"
     },
     {
       "market": "TADAWUL",
       "name": "Saudi Stock Exchange"
     }
   ]
   ```

### Example: Creating a Backtest

1. Navigate to `POST /backtests`
2. Click "Try it out"
3. Fill in the request body:
   ```json
   {
     "market": "US",
     "symbols": ["AAPL"],
     "start_date": "2024-01-01",
     "end_date": "2024-12-31",
     "strategy": "trend_following",
     "initial_capital": 100000
   }
   ```
4. Click "Execute"
5. You'll receive a `202 Accepted` response with a `run_id`

## Troubleshooting

### 401 Unauthorized

- Make sure you've authorized with a valid API key
- Check that the API key is active in the database
- Verify the API server is running

### 404 Not Found

- Ensure the API server is running on port 3001
- Check the URL: `http://localhost:3001/docs` (not 3000)

### CORS Issues

- Swagger UI should work from the same origin
- If accessing from a different domain, ensure CORS is configured

## API Server Port

The API runs on **port 3001** by default. You can change this by setting:

```bash
export PORT=3001  # or your preferred port
```

## Related Documentation

- See `API_ENDPOINTS.md` for detailed endpoint documentation
- See `START_SERVICES.md` for how to start all services
- See `SETUP_API_CREDENTIALS.md` for API key management

