# Internationalization (i18n) Implementation

## Overview
Full Arabic (RTL) and English (LTR) support with language switcher and proper direction handling.

## Features Implemented

### 1. Translation Files
- **Location**: `apps/web/messages/ar.json` and `apps/web/messages/en.json`
- **Structure**: Organized by sections (auth, validation, backtest, common, nav, dashboard, system)
- **Default Language**: Arabic (`ar`)

### 2. Language Switcher Component
- **Location**: `apps/web/src/components/language-switcher.tsx`
- **Features**:
  - Globe icon with current language label
  - Dropdown menu with Arabic/English options
  - Checkmark (✓) for active language
  - RTL-aware alignment
  - Persists preference in cookie and database
  - Full page reload to apply RTL/LTR direction

### 3. Integration Points

#### AppLayout (`src/components/app-layout.tsx`)
- Language switcher in top navigation bar
- All navigation items translated
- RTL-aware flexbox layouts
- Dynamic `dir` attribute based on locale

#### Dashboard Page (`src/app/app/page.tsx`)
- All text translated (title, stats, table headers)
- Status badges translated
- Empty state message translated

#### Root Layout (`src/app/layout.tsx`)
- Dynamic `lang` and `dir` attributes on `<html>` tag
- Proper font handling (Inter for LTR, system fonts for RTL)
- Graceful fallback if locale loading fails

### 4. Locale Detection Priority
1. **Cookie** (`NEXT_LOCALE`) - for quick switching
2. **User preference** (from database) - persistent per user
3. **Default** - Arabic (`ar`)

### 5. RTL/LTR Support
- **HTML Direction**: Set via `dir` attribute on `<html>` tag
- **CSS**: Tailwind RTL classes and conditional styling
- **Layout**: Flexbox with `flex-row-reverse` for RTL
- **Fonts**: System Arabic fonts for RTL, Inter for LTR

## Usage

### Using Translations in Server Components
```typescript
import { getTranslations } from 'next-intl/server';

export default async function MyPage() {
  const t = await getTranslations('dashboard');
  return <h1>{t('title')}</h1>;
}
```

### Using Translations in Client Components
```typescript
'use client';
import { useTranslations } from 'next-intl';

export function MyComponent() {
  const t = useTranslations('common');
  return <button>{t('save')}</button>;
}
```

### Language Switcher
The language switcher is already integrated into `AppLayout`. It:
- Shows current language with globe icon
- Allows switching between Arabic and English
- Persists preference in cookie and database
- Reloads page to apply RTL/LTR direction

## Translation Keys Structure

```
{
  "auth": { ... },           // Authentication messages
  "validation": { ... },     // Form validation messages
  "backtest": { ... },      // Backtest-related messages
  "common": { ... },        // Common UI elements
  "nav": { ... },           // Navigation items
  "dashboard": { ... },     // Dashboard page
  "system": { ... }         // System error messages
}
```

## Adding New Translations

1. **Add to both files** (`ar.json` and `en.json`):
   ```json
   {
     "my_section": {
       "my_key": "Arabic translation",
       "my_key": "English translation"
     }
   }
   ```

2. **Use in code**:
   ```typescript
   const t = await getTranslations('my_section');
   <p>{t('my_key')}</p>
   ```

## Best Practices

1. **Always translate both files** - Keep `ar.json` and `en.json` in sync
2. **Use semantic keys** - `dashboard.total_runs` not `dashboard.text1`
3. **Group related keys** - Use sections (nav, dashboard, etc.)
4. **Test RTL layout** - Verify layout works in both directions
5. **Handle long text** - Arabic text can be longer, design accordingly

## Testing

1. **Switch language**: Click globe icon in top nav
2. **Verify RTL**: Check `dir="rtl"` on `<html>` when Arabic is active
3. **Check persistence**: Refresh page, language should persist
4. **Test all pages**: Ensure all text is translated

## Troubleshooting

### Language not switching
- Clear browser cookies
- Check `NEXT_LOCALE` cookie is set
- Verify API route `/api/user/locale` works

### RTL not applying
- Check `dir` attribute on `<html>` tag
- Verify CSS classes use RTL-aware utilities
- Check browser console for errors

### Translations missing
- Verify translation files exist
- Check key names match exactly
- Ensure `getTranslations` uses correct namespace

