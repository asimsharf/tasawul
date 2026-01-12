# API Documentation

## OpenAPI/Swagger Integration

The Trading Platform API includes comprehensive OpenAPI 3.1 documentation generated using `utoipa` and served via Swagger UI.

## Accessing Documentation

### Swagger UI (Interactive)

**Public Access (Development):**
```bash
export DOCS_PUBLIC=true
cargo run --bin trading-api

# Then visit:
curl http://localhost:3001/docs
```

**Protected Access (Default):**
```bash
# Requires API key
curl -H "X-API-Key: your-api-key-here" http://localhost:3001/docs
```

### OpenAPI JSON Spec

The OpenAPI JSON specification is always publicly accessible:

```bash
curl http://localhost:3001/api-doc/openapi.json
```

This endpoint returns the complete OpenAPI 3.1 specification in JSON format, suitable for:
- Code generation (OpenAPI Generator, Swagger Codegen)
- API testing tools (Postman, Insomnia)
- Documentation tools
- API gateway integration

## Features

### Complete Endpoint Coverage

All API endpoints are documented with:
- HTTP method and path
- Request/response schemas
- Query parameters
- Path parameters
- Authentication requirements
- Error responses

### Security Scheme

The documentation includes the `ApiKeyAuth` security scheme:
- Type: API Key
- Header: `X-API-Key`
- Applied to all protected endpoints

### Error Response Schema

All endpoints document consistent error responses:
```json
{
  "code": "ERROR_CODE",
  "message": "Human-readable error message",
  "request_id": "uuid-optional"
}
```

### Tags and Organization

Endpoints are organized into logical groups:
- **Health**: Health check and monitoring
- **Market Data**: Market and symbol information
- **Backtests**: Backtest management
- **Reports**: Backtest reports

## Integration Examples

### Generate Client SDK

Using OpenAPI Generator:
```bash
curl http://localhost:3001/api-doc/openapi.json -o openapi.json
openapi-generator generate -i openapi.json -g rust -o ./generated-client
```

### Import into Postman

1. Open Postman
2. Import → Link
3. Enter: `http://localhost:3001/api-doc/openapi.json`
4. All endpoints and schemas will be imported

### Code Generation

The OpenAPI spec can be used with any OpenAPI-compatible tool:
- Swagger Codegen
- OpenAPI Generator
- go-swagger
- And many more...

## Versioning

The API version is automatically included from `Cargo.toml`:
- Current version: `0.1.0`
- Version is embedded in the OpenAPI spec's `info.version` field

## Environment Variables

- `DOCS_PUBLIC`: Set to `true` to make `/docs` publicly accessible (default: `false`)

## Testing

Integration tests verify the OpenAPI endpoints:

```bash
cargo test --package trading-api --test openapi_test
```

Tests verify:
- OpenAPI JSON endpoint returns valid spec
- Swagger UI endpoint is accessible (with appropriate auth)
- Spec includes required OpenAPI 3.1 fields

