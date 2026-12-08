export const defaults: { APP_PORT: number; API_PORT: number };
export interface LocalConfig { APP_PORT: number; API_PORT: number; appOrigin: string; apiOrigin: string }
export function localConfig(env?: Record<string, string | undefined>, directory?: URL): LocalConfig;
export function serviceEnvironment(config: LocalConfig): Record<string, string | undefined>;
export function tauriConfig(config: LocalConfig): { build: { devUrl: string } };
