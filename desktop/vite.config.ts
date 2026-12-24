import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
// @ts-expect-error 現有環境未包含 @types/node 型別套件
import process from "node:process";
import { localConfig } from "../scripts/local-config.mjs";
const config = localConfig();
const backendOrigin = config.apiOrigin;
const host = process.env.TAURI_DEV_HOST;

// 桌面前端開發設定。
export default defineConfig(() => ({
  plugins: [vue()],

  // 保留後端錯誤輸出。
  clearScreen: false,
  // 埠號由根目錄環境檔設定；埠被占用時直接失敗。
  preview: { port: config.APP_PORT, strictPort: true, host: "127.0.0.1" },
  server: {
    port: config.APP_PORT,
    proxy: {
      "/pos-session": backendOrigin,
      "/pos-manager": backendOrigin,
      "/pos-protected": backendOrigin,
      "/pos-transactions": backendOrigin,
      "/pos-shifts": backendOrigin,
    },
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: config.APP_PORT,
        }
      : undefined,
    watch: {
      // 忽略原生專案檔案變動。
      ignored: ["**/src-tauri/**"],
    },
  },
}));
