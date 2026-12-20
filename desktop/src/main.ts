import { createApp } from "vue";
import "./styles/fonts.css";
import "./styles/ui.css";

if (import.meta.env.DEV && window.location.pathname === "/ui-kit") {
  import("./components/ui/UiKit.vue").then(({ default: UiKit }) => createApp(UiKit).mount("#app"));
} else {
  import("./App.vue").then(({ default: App }) => createApp(App).mount("#app"));
}
