import { createApp } from "vue";

import { listen } from "@tauri-apps/api/event";

import App from "./App.vue";
import { i18n, initLanguage, LANGUAGE_CHANGED_EVENT } from "./i18n";
import { clientLanguage } from "./ipc/client";
import { router } from "./router";
import { initDesktopChrome } from "./lib/desktop";
import { log } from "./lib/log";
import { initTheme } from "./lib/theme";
import { initTitleBarStyle } from "./lib/titleBarStyle";
import "./style.css";

// Follow the OS light/dark preference, and behave like a native window.
initTheme();
initTitleBarStyle();
initDesktopChrome();

// Funnel uncaught frontend errors into the GUI session log so they show up in
// Settings → GUI Logs. A reentrancy guard keeps a logging failure from looping back
// through `unhandledrejection`.
let inErrorHandler = false;
function logUncaught(prefix: string, detail: unknown): void {
  if (inErrorHandler) return;
  inErrorHandler = true;
  try {
    const msg = detail instanceof Error ? `${detail.message}\n${detail.stack ?? ""}` : String(detail);
    log.error(`${prefix}: ${msg}`);
  } finally {
    inErrorHandler = false;
  }
}
window.addEventListener("error", (e) => logUncaught("uncaught error", e.error ?? e.message));
window.addEventListener("unhandledrejection", (e) => logUncaught("unhandled rejection", e.reason));

const app = createApp(App);
app.config.errorHandler = (err) => logUncaught("vue error", err);
app.use(router).use(i18n);
void initLanguage(clientLanguage, (apply) =>
  listen<string>(LANGUAGE_CHANGED_EVENT, (event) => apply(event.payload)),
).finally(() => app.mount("#app"));
