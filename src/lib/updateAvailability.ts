import config from '../../src-tauri/tauri.conf.json';

// Keep update controls hidden until a signed release endpoint is configured.
export const updatesConfigured =
  Boolean(config.plugins.updater.pubkey.trim()) &&
  config.plugins.updater.endpoints.some((endpoint: string) => Boolean(endpoint.trim()));
