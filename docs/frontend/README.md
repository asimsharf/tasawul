# Trading Platform Web App

Production-grade SaaS web application for the Trading Platform API.

## Tech Stack

- **Next.js 14+** (App Router) with TypeScript
- **TailwindCSS** + **shadcn/ui** components
- **NextAuth.js** for authentication
- **Prisma** + PostgreSQL for database
- **TanStack Query** for data fetching
- **Recharts** for charts
- **Zod** for validation

## Setup

### 1. Install Dependencies

```bash
cd apps/web
pnpm install
```

### 2. Configure Environment

Copy `.env.example` to `.env` and fill in the values:

```bash
cp .env.example .env
```

Required variables:
- `DATABASE_URL` - PostgreSQL connection string
- `NEXTAUTH_SECRET` - Generate with: `openssl rand -base64 32`
- `NEXTAUTH_URL` - Your app URL (e.g., `http://localhost:3000`)
- `ENCRYPTION_KEY` - 32-byte base64 key for API key encryption (generate with: `openssl rand -base64 32`)

Optional:
- `DEFAULT_RUST_API_BASE_URL` - Default Rust API URL
- `STRIPE_SECRET_KEY` - For billing features
- `ENABLE_EMAIL_MAGIC_LINK` - Enable email magic link auth

### 3. Database Setup

```bash
# Generate Prisma client
pnpm prisma:generate

# Run migrations
pnpm prisma:migrate

# (Optional) Seed database with test user
pnpm prisma:seed
```

Test user credentials:
- Email: `test@example.com`
- Password: `password123`

### 4. Run Development Server

```bash
pnpm dev
```

The app will be available at `http://localhost:3000`.

## Features

### Authentication
- Email/password sign up and sign in
- Optional email magic link (if enabled)
- Session management via NextAuth.js

### Multi-Tenant Organizations
- Users can belong to multiple organizations
- Role-based access control (OWNER, ADMIN, MEMBER, VIEWER)
- Organization switcher in navigation

### API Credentials Management
- Store and encrypt API keys (AES-256-GCM)
- Test connection to Rust API
- Rotate credentials
- Key hints (last 4 chars) for display

### Backtest Management
- Create backtest jobs via form
- View runs list with filtering
- Real-time status polling
- View detailed metrics and reports
- Compare multiple runs side-by-side

### Audit Logging
- Track all key actions
- Organization-scoped logs
- User activity tracking

### Billing (Scaffolding)
- Stripe integration ready
- Plan management UI
- Billing page (disabled if Stripe not configured)

## Project Structure

```
apps/web/
├── prisma/
│   ├── schema.prisma       # Database schema
│   └── seed.ts             # Seed script
├── src/
│   ├── app/                 # Next.js App Router pages
│   │   ├── api/             # API routes
│   │   ├── auth/            # Auth pages
│   │   └── app/             # Protected app pages
│   ├── components/          # React components
│   │   ├── ui/              # shadcn/ui components
│   │   └── ...              # Feature components
│   ├── lib/                 # Utilities
│   │   ├── auth.ts          # Auth helpers
│   │   ├── db.ts            # Prisma client
│   │   ├── encryption.ts   # API key encryption
│   │   └── rbac.ts          # Role-based access control
│   └── server/              # Server-only code
│       └── rustApi.ts       # Rust API client (BFF)
└── public/                  # Static assets
```

## Security

- **API Keys**: Encrypted at rest using AES-256-GCM
- **Server-Side Only**: All Rust API calls happen server-side
- **Organization Scoping**: All queries scoped to user's organizations
- **RBAC**: Role-based access control enforced
- **CSRF Protection**: Built into NextAuth.js

## Development

### Adding New Pages

1. Create page in `src/app/app/[page-name]/page.tsx`
2. Use `requireAuth()` for protected pages
3. Use `requireOrgAccess()` for org-scoped pages

### Adding API Routes

1. Create route in `src/app/api/[route]/route.ts`
2. Use `requireAuth()` for authentication
3. Use `getRustApiClient()` for Rust API calls

### Adding Components

1. UI components go in `src/components/ui/`
2. Feature components go in `src/components/`
3. Use shadcn/ui for base components

## Deployment

### Build

```bash
pnpm build
```

### Start Production Server

```bash
pnpm start
```

### Environment Variables

Ensure all required environment variables are set in production:
- `DATABASE_URL`
- `NEXTAUTH_SECRET`
- `NEXTAUTH_URL`
- `ENCRYPTION_KEY`

## Notes

- The Rust API client (`rustApi.ts`) requires an active API credential for the organization
- Status polling happens client-side for queued/running backtests
- All sensitive operations are logged to audit log
- Billing features are scaffolded but require Stripe configuration

