import { createApp } from "vue";
import "./styles/fonts.css";
import "./styles/ui.css";
import "./styles/tokens.css";
import { pageForPath, withoutTrailingSlash, type ErrorKind } from "./errorPages";

const pathname = withoutTrailingSlash(window.location.pathname);

if (import.meta.env.DEV && window.location.pathname === "/ui-kit") {
  import("./components/ui/UiKit.vue").then(({ default: UiKit }) => createApp(UiKit).mount("#app"));
} else if (pathname === "/customer-display") {
  import("./components/CustomerDisplay.vue").then(({ default: CustomerDisplay }) => createApp(CustomerDisplay).mount("#app"));
} else if (import.meta.env.DEV && /^\/__errors\/(404|500|403|maintenance)$/.test(window.location.pathname)) {
  const kind = window.location.pathname.split('/')[2] as ErrorKind;
  import("./components/ErrorStandalone.vue").then(({ default: Standalone }) => createApp(Standalone, { kind, preview: true }).mount("#app"));
} else if (pageForPath(window.location.pathname) === "404") {
  // 未知網址：不載入收銀台，也不發出登入檢查。
  import("./components/ErrorStandalone.vue").then(({ default: Standalone }) => createApp(Standalone, { kind: "404" }).mount("#app"));
} else {
  import("./App.vue").then(({ default: App }) => createApp(App).mount("#app"));
}
