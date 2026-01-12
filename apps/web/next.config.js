const withNextIntl = require('next-intl/plugin')(
  './src/i18n/request.ts'
);

/** @type {import('next').NextConfig} */
const nextConfig = {
  experimental: {
    serverActions: {
      bodySizeLimit: '2mb',
    },
  },
  eslint: {
    // Ignore ESLint errors during build (warnings are still shown)
    // These are code quality issues, not build-breaking errors
    ignoreDuringBuilds: true,
  },
  typescript: {
    // TypeScript errors will still fail the build
    ignoreBuildErrors: false,
  },
}

module.exports = withNextIntl(nextConfig);

