import { readFileSync, existsSync } from "node:fs";
import { parseEnv } from "node:util";
const root = new URL("../", import.meta.url);
export const defaults = JSON.parse(readFileSync(new URL("local-ports.json", import.meta.url), "utf8"));
export function localConfig(env = process.env, directory = root) {
  const file = new URL(".env", directory);
  const values = { ...defaults, ...(existsSync(file) ? parseEnv(readFileSync(file, "utf8")) : {}), ...env };
  const ports = {};
  for (const key of ["APP_PORT", "API_PORT"]) {
    const value = String(values[key]);
    if (!/^[0-9]+$/.test(value) || Number(value) < 1 || Number(value) > 65535) throw new Error(`${key} 必須為 1 至 65535 的整數`);
    ports[key] = Number(value);
  }
  if (ports.APP_PORT === ports.API_PORT) throw new Error("APP_PORT 與 API_PORT 不可相同");
  return { ...ports, appOrigin: `http://127.0.0.1:${ports.APP_PORT}`, apiOrigin: `http://127.0.0.1:${ports.API_PORT}` };
}
export function serviceEnvironment(config) {
  return { ...process.env, APP_PORT: String(config.APP_PORT), API_PORT: String(config.API_PORT), APP_URL: config.apiOrigin };
}
export function tauriConfig(config) {
  return { build: { devUrl: config.appOrigin } };
}
