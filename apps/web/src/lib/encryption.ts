import crypto from 'node:crypto';

const ALGORITHM = 'aes-256-gcm';
const IV_LENGTH = 16;
const AUTH_TAG_LENGTH = 16;
const SALT_LENGTH = 64;

/**
 * Encrypt API key using AES-256-GCM
 * Returns: base64(IV + salt + authTag + encryptedData)
 */
export function encryptApiKey(apiKey: string, encryptionKey: string): string {
  const key = Buffer.from(encryptionKey, 'base64');
  
  const iv = crypto.randomBytes(IV_LENGTH);
  const salt = crypto.randomBytes(SALT_LENGTH);
  
  const cipher = crypto.createCipheriv(ALGORITHM, key, iv);
  
  let encrypted = cipher.update(apiKey, 'utf8');
  encrypted = Buffer.concat([encrypted, cipher.final()]);
  
  const authTag = cipher.getAuthTag();
  
  // Combine: IV + salt + authTag + encrypted
  const combined = Buffer.concat([
    iv,
    salt,
    authTag,
    encrypted,
  ]);
  
  return combined.toString('base64');
}

/**
 * Decrypt API key using AES-256-GCM
 */
export function decryptApiKey(encryptedData: string, encryptionKey: string): string {
  const key = Buffer.from(encryptionKey, 'base64');
  const combined = Buffer.from(encryptedData, 'base64');
  
  // Extract components
  const iv = combined.subarray(0, IV_LENGTH);
  // salt is extracted but not used in decryption (it's only used during encryption)
  combined.subarray(IV_LENGTH, IV_LENGTH + SALT_LENGTH); // salt
  const authTag = combined.subarray(
    IV_LENGTH + SALT_LENGTH,
    IV_LENGTH + SALT_LENGTH + AUTH_TAG_LENGTH
  );
  const encrypted = combined.subarray(IV_LENGTH + SALT_LENGTH + AUTH_TAG_LENGTH);
  
  const decipher = crypto.createDecipheriv(ALGORITHM, key, iv);
  decipher.setAuthTag(authTag);
  
  let decrypted = decipher.update(encrypted);
  decrypted = Buffer.concat([decrypted, decipher.final()]);
  
  return decrypted.toString('utf8');
}

/**
 * Get last 4 characters of API key for hint display
 */
export function getKeyHint(apiKey: string): string {
  return apiKey.slice(-4);
}

