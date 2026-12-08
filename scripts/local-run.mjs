import { spawn } from "node:child_process";
import { localConfig, serviceEnvironment, tauriConfig } from "./local-config.mjs";
const config = localConfig();
const env = serviceEnvironment(config);
const root = new URL("../", import.meta.url);
const children = [];
function run(command, args, folder) {
  const child = spawn(command, args, { cwd: new URL(folder, root), env, stdio: "inherit", detached: process.platform !== "win32" });
  children.push(child);
  child.on("error", (error) => { console.error(error.message); stop(1); });
  child.on("exit", (code, signal) => stop(code ?? (signal ? 1 : 0)));
}
let stopping = false;
function stop(code) {
  if (stopping) return;
  stopping = true;
  for (const child of children) {
    if (!child.pid) continue;
    try {
      if (process.platform === "win32") child.kill("SIGTERM");
      else process.kill(-child.pid, "SIGTERM");
    } catch (error) { if (error.code !== "ESRCH") throw error; }
  }
  process.exitCode = code;
}
process.on("SIGINT", () => stop(130));
process.on("SIGTERM", () => stop(143));
const [mode, ...args] = process.argv.slice(2);
if (mode === "tauri") {
  const [command, ...rest] = args;
  run("npm", ["exec", "--", "tauri", command, ...(command === "dev" ? ["--config", JSON.stringify(tauriConfig(config))] : []), ...rest], "desktop/");
} else if (mode === "backend" || mode === "all") {
  run("cargo", ["run", "--offline", "--locked", "--", "serve", "--host", "127.0.0.1", "--port", String(config.API_PORT)], "backend/");
  if (mode === "all") run("npm", ["run", "dev", "--", "--host", "127.0.0.1"], "desktop/");
} else throw new Error("請指定 all、backend 或 tauri");
