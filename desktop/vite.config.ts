import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
// @ts-expect-error 現有環境未包含 @types/node 型別套件
import process from "node:process";
const backendOrigin = process.env.POS_BACKEND_ORIGIN || "http://127.0.0.1:8014";
const host = process.env.TAURI_DEV_HOST;

// 桌面前端開發設定。
export default defineConfig(() => ({
  plugins: [vue()],

  // 保留後端錯誤輸出。
  clearScreen: false,
  // 預設埠可由 CLI 覆寫；埠被占用時直接失敗。
  server: {
    port: 1423,
    proxy: {
      "/pos-session": backendOrigin,
      "/pos-manager": backendOrigin,
      "/pos-protected": backendOrigin,
    },
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 忽略原生專案檔案變動。
      ignored: ["**/src-tauri/**"],
    },
  },
}));
