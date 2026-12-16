import { createRouter, createWebHashHistory } from "vue-router";

// Hash history: the webview loads from a file/asset origin, so hash routing
// avoids server-rewrite assumptions.
export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", redirect: "/overview" },
    {
      // The home/dashboard: a glance at the running system. Owns the daemon-down
      // hero, so it stays reachable when the socket is unreachable.
      path: "/overview",
      name: "overview",
      component: () => import("@/views/OverviewView.vue"),
    },
    {
      // Settings (the page is labelled "Settings"; the route name stays
      // "general" so the tray/links and the daemon-free set don't churn).
      path: "/general",
      name: "general",
      component: () => import("@/views/GeneralView.vue"),
    },
    // `title` is the catalog key of each view's own PageHeader title, so the
    // daemon-down screen (rendered by AppShell when the socket is unreachable)
    // shows the same translated toolbar title - without the view's action buttons.
    {
      path: "/php",
      name: "php",
      meta: { title: "nav.php" },
      component: () => import("@/views/PhpView.vue"),
    },
    {
      path: "/node",
      name: "node",
      meta: { title: "nav.node" },
      component: () => import("@/views/NodeView.vue"),
    },
    {
      path: "/sites",
      name: "sites",
      meta: { title: "nav.sites" },
      component: () => import("@/views/SitesView.vue"),
    },
    {
      path: "/tooling",
      name: "tooling",
      meta: { title: "nav.tooling" },
      component: () => import("@/views/ToolingView.vue"),
    },
    {
      path: "/services",
      name: "services",
      meta: { title: "nav.services" },
      component: () => import("@/views/ServicesView.vue"),
    },
    {
      path: "/proxies",
      name: "proxies",
      meta: { title: "nav.proxies" },
      component: () => import("@/views/ProxiesView.vue"),
    },
    // The Dumps page became Insights; old links and bookmarks land there.
    { path: "/dumps", redirect: "/insights" },
    {
      path: "/insights",
      name: "insights",
      meta: { title: "nav.insights" },
      component: () => import("@/views/InsightsView.vue"),
    },
    {
      path: "/lan",
      name: "lan",
      meta: { title: "nav.lan" },
      component: () => import("@/views/LanView.vue"),
    },
    {
      path: "/integrations",
      name: "integrations",
      meta: { title: "nav.share" },
      component: () => import("@/views/IntegrationsView.vue"),
    },
    {
      // Standalone viewer rendered in the separate "dumps" window (no app shell).
      path: "/dumps-window",
      name: "dumps-window",
      component: () => import("@/views/DumpsWindowView.vue"),
    },
    {
      path: "/mail",
      name: "mail",
      meta: { title: "nav.mail" },
      component: () => import("@/views/MailView.vue"),
    },
    {
      // The separate "Mails" window loads this route. `standalone` tells App.vue
      // to render it bare (no sidebar/titlebar) and skip the daemon poller.
      path: "/mails-viewer",
      name: "mails-viewer",
      meta: { standalone: true },
      component: () => import("@/views/MailsViewerView.vue"),
    },
    {
      // The tray quick panel window loads this route (no app shell).
      path: "/tray-panel",
      name: "tray-panel",
      meta: { standalone: true },
      component: () => import("@/views/TrayPanelView.vue"),
    },
    {
      path: "/doctor",
      name: "doctor",
      meta: { title: "nav.doctor" },
      component: () => import("@/views/DoctorView.vue"),
    },
    // The About page moved into Settings; the tray's About and "Update…" items
    // still navigate to /about, so land them on Settings.
    { path: "/about", redirect: "/general" },
  ],
});
