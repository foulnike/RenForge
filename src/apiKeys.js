import { invoke } from '@tauri-apps/api/core';

export const defaultApiUrl = 'https://api.openai.com/v1';

// Keep the legacy entry until Windows has accepted it. Never copy a key back to WebView storage.
export async function migrateApiKey(storage = localStorage, call = invoke) {
  const key = storage.getItem('renforge_api_key');
  if (key === null) return;
  if (key.trim()) {
    const baseUrl = storage.getItem('renforge_api_url') || defaultApiUrl;
    await call('set_api_key', { baseUrl, key });
  }
  storage.removeItem('renforge_api_key');
}
