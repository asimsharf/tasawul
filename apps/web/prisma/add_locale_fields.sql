-- Add locale fields to users and organizations tables
-- Run this manually if migrate deploy doesn't work

ALTER TABLE "users" ADD COLUMN IF NOT EXISTS "locale" TEXT NOT NULL DEFAULT 'ar';
ALTER TABLE "organizations" ADD COLUMN IF NOT EXISTS "locale" TEXT;

