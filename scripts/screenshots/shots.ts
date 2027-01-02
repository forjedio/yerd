import type { CustomStepName } from "./custom-steps";
import type { Ftl, Params } from "./i18n";

/**
 * Text to match: a bare string is a GUI catalog key resolved per language,
 * `{ key, params }` fills its placeholders, and `{ raw }` is an untranslated literal.
 */
export type Text = string | { key: string; params?: Params } | { raw: string };

/**
 * An element. A string is a strict Playwright selector in which `{t:key}` or
 * `{t:key|name=value,...}` tokens become the catalog string. The object form
 * filters `css` by `text`, optionally to visible elements, then picks `nth`
 * (`-1` is the last match); without `nth` it must match exactly one element.
 */
export type Target = string | { css: string; text?: Text; nth?: number; visible?: true };

/** One action in a shot, run in order after the page settles. */
export type Step =
  | { click: Target }
  | { hover: Target }
  | { fill: Target; value: string }
  | { press: string; on?: Target }
  | { focus: Target }
  | { select: Target; value?: string; labelContains?: string }
  | { check: Target }
  | { scroll: Target; block?: "start" | "center" | "end"; closest?: string }
  | { waitFor: Target }
  | { wait: number }
  | { clock: number }
  | { custom: CustomStepName; args?: Record<string, unknown> };

/** Options for `mock.js`, exposed to it as `window.__SHOT` alongside `theme` and `lang`. */
export type MockOptions = Record<string, unknown>;

/** What a mock function can use to build language-dependent mock data. */
export interface MockContext {
  lang: string;
  L: (key: string, params?: Params) => string;
  ftl: (file: string) => Ftl;
}

/** One screenshot, written as `<id>-<theme>.webp` per language. */
export interface Shot {
  id: string;
  route: string;
  mock?: MockOptions | ((ctx: MockContext) => MockOptions);
  viewport?: { width: number; height: number };
  dsf?: number;
  steps?: Step[];
  crop?: "dialog";
  keepMouse?: true;
}

/** Default window size in CSS pixels. */
export const DEFAULT_VIEWPORT = { width: 1312, height: 860 };
/** Default device scale factor, giving 1640px wide images. */
export const DEFAULT_DSF = 1.25;
/** The compact layout's window size. */
export const COMPACT = { width: 1040, height: 760 };
/** Scale factor that keeps compact shots 1640px wide. */
export const COMPACT_DSF = 1640 / 1040;
/** The frozen clock: 2026-11-27 11:03:20 in Europe/London (UTC in November). */
export const NOW = Date.UTC(2026, 10, 27, 11, 3, 20);

const B32 = "b".repeat(32);
const TALL = { width: 1312, height: 1000 };
const POPOUT = { width: 1312, height: 906 };
const COMPACT_TALL = { width: 1040, height: 860 };
const LARAVEL_LANGUAGE: Record<string, string> = { laravel_rust: "Rust", laravel_go: "Go" };
const FRAMEWORK: Record<string, string> = { laravel_go: "go", laravel: "laravel", wordpress: "wordpress" };

function createMock(starter: string, createState = "running", extra: MockOptions = {}): MockOptions {
  return { createState, createFramework: FRAMEWORK[starter] ?? "rust", ...extra };
}

/** The Sites page's New site dialog with `starter` picked, `name` typed and HTTPS on. */
function openCreate(starter = "laravel_rust", name = "orders"): Step[] {
  const language = LARAVEL_LANGUAGE[starter];
  return [
    { click: { css: "button", text: "sites.view.newSite", nth: 0 } },
    { wait: 800 },
    { click: `[data-starter="${language ? "laravel" : starter}"]` },
    ...(language
      ? [{ click: `[aria-label="{t:siteCreate.project.laravelLanguage}"] [role="radio"]:has-text("${language}")` }]
      : []),
    { fill: '[aria-label="{t:siteCreate.project.name}"]', value: name },
    { check: '[aria-label="{t:siteCreate.project.serveHttps}"]' },
    { wait: 600 },
  ];
}

const nextOptions: Step[] = [{ click: { css: "button", text: "siteCreate.dialog.nextOptions" } }];
const createSite: Step[] = [{ click: { css: "button", text: "siteCreate.dialog.createSite" } }];

/** `openCreate` stepped on to the Options screen. */
function openOptions(starter?: string, name?: string): Step[] {
  return [...openCreate(starter, name), ...nextOptions, { wait: 800 }];
}

const fillWordPress: Step[] = [
  { fill: "#ns-wp-title", value: "The Journal" },
  { fill: "#ns-wp-admin-user", value: "alex" },
  { fill: "#ns-wp-admin-email", value: "alex@example.com" },
  { fill: "#ns-wp-admin-password", value: "^G8LaeYKnBhzk2JbyVQ!" },
  { focus: "#ns-wp-admin-email" },
  { wait: 400 },
];

/** Submit the create dialog and move the clock on `ms`, leaving the job running. */
function createRunning(ms: number): Step[] {
  return [...createSite, { clock: ms }, { wait: 1500 }];
}

/** Submit the create dialog and move the clock on `ms` until the job has finished. */
function createDone(ms: number): Step[] {
  return [...createSite, { wait: 300 }, { clock: ms }, { wait: 2500 }];
}

const openProcesses: Step[] = [
  { click: '[data-site="acme-shop"]' },
  { wait: 1200 },
  { scroll: '[data-testid="processes-card"]', closest: "section", block: "center" },
  { wait: 400 },
];

/** The GUI profile with another tool's settings for some folders, its reasons localised like the daemon's. */
function migrationMock({ ftl }: MockContext): MockOptions {
  const sites = ftl("daemon-sites");
  return {
    gui: true,
    migration: {
      reasons: {
        notInFile: sites("daemon-migrate-reason-not-in-project-file"),
        runtime: sites("daemon-migrate-reason-runtime-unsupported"),
        database: sites("daemon-migrate-reason-database-not-created"),
        nameTaken: sites("daemon-migrate-conflict-name-taken", { by: "crm" }),
      },
    },
  };
}

function selectSite(name: string): Step[] {
  return [{ click: `[data-site="${name}"]` }, { wait: 900 }];
}

/** Open the inspector's actions menu for `name`. */
function siteMenu(name: string): Step[] {
  return [{ click: `[aria-label="{t:sites.actions.moreLabel|site=${name}}"]` }, { wait: 500 }];
}

function menuItem(key: string): Step[] {
  return [{ click: { css: '[role="menuitem"]', text: key, nth: 0 } }, { wait: 600 }];
}

/** Scroll the inspector to bring `selector` into view. */
function scrollInspector(selector: string, block: "start" | "center" | "end" = "center"): Step[] {
  return [{ scroll: selector, block }, { wait: 400 }];
}

/** The Share providers dialog with `provider` selected. */
function openProviders(provider: string): Step[] {
  return [
    { click: { css: "button", text: "integrations.providers", nth: 0 } },
    { wait: 800 },
    { click: `[data-testid="provider-${provider}"]` },
    { wait: 600 },
  ];
}

const WORKTREES: MockOptions = { gui: true, worktrees: true };
const WORKTREE_READY = "acme-shop-feature-checkout";

/** The Add worktree dialog of acme-shop with `branch` typed. */
function openAddWorktree(branch: string): Step[] {
  return [
    ...selectSite("acme-shop"),
    ...siteMenu("acme-shop"),
    ...menuItem("sites.worktree.addItem"),
    { fill: "#worktree-branch", value: branch },
    { wait: 400 },
  ];
}

function finding(doctor: Ftl, code: string, severity: string, id: string, params: Params = {}, remedy: string | null = null) {
  return { code, severity, title: doctor(`doctor-${id}-title`), detail: doctor(`doctor-${id}-detail`, params), remedy };
}

function welcome(step: number): Shot {
  return {
    id: `welcome${step}`,
    route: "/overview",
    mock: { gui: true, onboarding: true },
    steps: [{ custom: "welcomeJourney", args: { step } }],
  };
}

/** Every docs screenshot. */
export const shots: Shot[] = [
  { id: "insights-overview", route: "/insights" },
  {
    id: "insights-requests",
    route: "/insights",
    steps: [{ click: 'nav [data-tab="requests"]' }, { wait: 1500 }, { click: `[data-id="${B32}"]` }, { wait: 1500 }],
  },
  { id: "insights-issues", route: "/insights", steps: [{ click: 'nav [data-tab="issues"]' }, { wait: 1500 }] },
  {
    id: "insights-settings",
    route: "/insights",
    viewport: TALL,
    steps: [{ click: '[data-testid="settings"]' }, { wait: 1200 }],
  },
  { id: "insights-live-feed", route: "/dumps-window", mock: { window: "dumps" }, viewport: POPOUT, steps: [{ wait: 1000 }] },
  { id: "insights-empty", route: "/insights", mock: { recording: false, site: "acme-shop" } },

  { id: "site-processes", route: "/sites", steps: openProcesses },
  {
    id: "site-process-add",
    route: "/sites",
    steps: [
      ...openProcesses,
      { click: { css: '[data-testid="processes-card"] button', text: "sites.processes.add" } },
      { wait: 600 },
      { click: '[data-preset="queue"]' },
      { wait: 400 },
    ],
  },
  {
    id: "site-process-settings",
    route: "/sites",
    steps: [...openProcesses, { click: '[data-testid="processes-settings"]' }, { wait: 600 }],
  },
  {
    id: "site-process-logs",
    route: "/sites",
    steps: [...openProcesses, { click: '[aria-label="{t:sites.processes.logsLabel|name=vite}"]' }, { wait: 900 }],
  },
  {
    id: "site-process-defaults",
    route: "/general",
    steps: [{ scroll: '[data-testid="spd-idle_minutes"]', closest: "section", block: "center" }, { wait: 500 }],
  },

  { id: "laravel-rust-site", route: "/sites", steps: [{ custom: "revealSite", args: { site: "storefront" } }] },
  { id: "create-laravel-rust-1", route: "/sites", mock: createMock("laravel_rust"), steps: openCreate() },
  { id: "create-laravel-rust-2", route: "/sites", mock: createMock("laravel_rust"), steps: openOptions() },
  {
    id: "create-laravel-rust-3",
    route: "/sites",
    mock: createMock("laravel_rust"),
    steps: [...openOptions(), ...createRunning(95_000)],
  },
  {
    id: "create-laravel-rust-4",
    route: "/sites",
    mock: createMock("laravel_rust", "done"),
    steps: [...openOptions(), ...createDone(252_000)],
  },

  { id: "create-laravel-go-1", route: "/sites", mock: createMock("laravel_go"), steps: openCreate("laravel_go") },
  { id: "create-laravel-go-2", route: "/sites", mock: createMock("laravel_go"), steps: openOptions("laravel_go") },
  {
    id: "create-laravel-go-3",
    route: "/sites",
    mock: createMock("laravel_go"),
    steps: [...openOptions("laravel_go"), ...createRunning(25_000)],
  },
  {
    id: "create-laravel-go-4",
    route: "/sites",
    mock: createMock("laravel_go", "done"),
    steps: [...openOptions("laravel_go"), ...createDone(48_000)],
  },

  { id: "create-laravel-1", route: "/sites", mock: createMock("laravel"), steps: openCreate("laravel", "bookings") },
  {
    id: "create-laravel-2",
    route: "/sites",
    mock: createMock("laravel", "running", { gui: true }),
    steps: [...openOptions("laravel", "storefront"), { click: '[data-kit="vue"]' }, { wait: 400 }],
  },
  {
    id: "create-laravel-3",
    route: "/sites",
    mock: createMock("laravel", "running", { gui: true }),
    steps: [...openOptions("laravel", "storefront"), { click: '[data-kit="vue"]' }, ...createRunning(5_000)],
  },
  {
    id: "create-laravel-4",
    route: "/sites",
    mock: createMock("laravel", "done", { gui: true }),
    steps: [...openOptions("laravel", "storefront"), { click: '[data-kit="vue"]' }, ...createDone(52_000)],
  },
  { id: "create-wordpress-1", route: "/sites", mock: createMock("wordpress"), steps: openCreate("wordpress", "journal") },
  {
    id: "create-wordpress-2",
    route: "/sites",
    mock: createMock("wordpress", "running", { gui: true }),
    steps: [...openOptions("wordpress", "journal"), ...fillWordPress],
  },
  {
    id: "create-wordpress-3",
    route: "/sites",
    mock: createMock("wordpress", "running", { gui: true, createPhase: "Configuring" }),
    steps: [...openOptions("wordpress", "journal"), ...fillWordPress, ...createRunning(5_000)],
  },
  {
    id: "create-wordpress-4",
    route: "/sites",
    mock: createMock("wordpress", "done", { gui: true }),
    steps: [...openOptions("wordpress", "journal"), ...fillWordPress, ...createDone(52_000)],
  },

  { id: "sites", route: "/sites", mock: { gui: true }, steps: selectSite("acme-shop") },
  {
    id: "site-actions-menu",
    route: "/sites",
    mock: { gui: true },
    keepMouse: true,
    steps: [
      ...selectSite("acme-shop"),
      ...siteMenu("acme-shop"),
      { hover: { css: '[role="menuitem"]', text: "sites.actions.moveToGroup", nth: 0 } },
      { wait: 600 },
    ],
  },
  {
    id: "site-tinker",
    route: "/sites",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [
      ...selectSite("acme-shop"),
      ...siteMenu("acme-shop"),
      ...menuItem("sites.actions.tinker"),
      {
        fill: '[data-testid="tinker-code"]',
        value: "Order::query()\n    ->where('created_at', '>=', now()->subDay())\n    ->selectRaw('status, count(*) as total')\n    ->groupBy('status')\n    ->pluck('total', 'status')",
      },
      { click: '[data-testid="tinker-run"]' },
      { waitFor: { css: '[data-testid="tinker-status"] span', text: "sites.tinker.succeeded" } },
      { wait: 400 },
    ],
  },
  {
    id: "site-tinker-history",
    route: "/sites",
    mock: { gui: true, tinkerHistory: true },
    dsf: 2,
    crop: "dialog",
    keepMouse: true,
    steps: [
      ...selectSite("acme-shop"),
      ...siteMenu("acme-shop"),
      ...menuItem("sites.actions.tinker"),
      { click: '[data-testid="tinker-history"]' },
      { wait: 500 },
      { hover: { css: '[data-testid="tinker-history-item"]', nth: 1 } },
      { wait: 300 },
    ],
  },
  {
    id: "site-domain-dialog",
    route: "/sites",
    mock: { gui: true },
    steps: [
      ...selectSite("acme-shop"),
      ...scrollInspector('[data-testid="domains-card"]'),
      { click: { css: "button", text: "sites.domains.add", nth: 0 } },
      { wait: 500 },
      { fill: { css: '[role="dialog"] input', nth: 0 }, value: "api.acme-shop.test" },
      { wait: 300 },
    ],
  },
  {
    id: "site-header-dialog",
    route: "/sites",
    mock: { gui: true },
    steps: [
      ...selectSite("acme-shop"),
      ...scrollInspector('[data-testid="domains-card"]'),
      { click: { css: "button", text: "sites.headers.add", nth: 0 } },
      { wait: 500 },
      { fill: { css: '[role="dialog"] input', nth: 0 }, value: "Access-Control-Allow-Credentials" },
      { fill: { css: '[role="dialog"] input', nth: 1 }, value: "true" },
      { wait: 300 },
    ],
  },
  {
    id: "site-inspector-domains",
    route: "/sites",
    mock: { gui: true },
    steps: [...selectSite("acme-shop"), ...scrollInspector('[data-testid="domains-card"]')],
  },
  {
    id: "site-link-folder",
    route: "/overview",
    mock: { gui: true },
    steps: [
      { click: { css: "button", text: "overview.actions.linkFolder" } },
      { wait: 1200 },
      { fill: '[data-testid="link-path"]', value: "~/Code/storefront" },
      { press: "Tab", on: '[data-testid="link-path"]' },
      { wait: 800 },
    ],
  },
  {
    id: "site-link-import",
    route: "/overview",
    mock: migrationMock,
    steps: [
      { click: { css: "button", text: "overview.actions.linkFolder" } },
      { wait: 1200 },
      { fill: '[data-testid="link-path"]', value: "~/Code/storefront" },
      { press: "Tab", on: '[data-testid="link-path"]' },
      { wait: 800 },
      { click: '[data-testid="migration-details-toggle"]' },
      { wait: 500 },
    ],
  },
  {
    id: "site-import-settings",
    route: "/sites",
    mock: migrationMock,
    steps: [
      ...selectSite("portal"),
      ...siteMenu("portal"),
      { click: { css: '[role="menuitem"]', text: { key: "sites.migration.menuItem", params: { tool: "Lerd" } }, nth: 0 } },
      { wait: 600 },
      { waitFor: '[data-testid="migration-contents"]' },
      { wait: 400 },
    ],
  },
  {
    id: "sites-bulk-import",
    route: "/sites",
    mock: migrationMock,
    viewport: { width: 1312, height: 1000 },
    steps: [
      { click: '[data-testid="bulk-import-open"]' },
      { waitFor: '[data-testid="bulk-sites"]' },
      { click: { css: '[role="radio"]', text: { raw: "Lerd" } } },
      { waitFor: '[data-testid="bulk-sites"]' },
      { wait: 400 },
      { click: { css: '[data-testid="bulk-site-toggle"]', nth: 0 } },
      { wait: 500 },
    ],
  },
  {
    id: "site-new-group",
    route: "/sites",
    mock: { gui: true },
    steps: [
      ...selectSite("status-page"),
      ...siteMenu("status-page"),
      { click: { css: '[role="menuitem"]', text: "sites.actions.moveToGroup", nth: 0 } },
      { wait: 400 },
      ...menuItem("sites.actions.newGroup"),
      { fill: '[aria-label="{t:sites.actions.newGroupName}"]', value: "Side projects" },
      { wait: 300 },
    ],
  },
  {
    id: "site-routing-rules",
    route: "/sites",
    mock: { gui: true },
    steps: [...selectSite("portal"), ...siteMenu("portal"), ...menuItem("sites.actions.routing")],
  },
  {
    id: "site-unpark-confirm",
    route: "/sites",
    mock: { gui: true },
    steps: [...selectSite("acme-shop"), { click: { css: '[data-testid="inspector-footer-action"]', nth: 0 } }, { wait: 600 }],
  },
  {
    id: "site-web-root",
    route: "/sites",
    mock: { gui: true },
    steps: [...selectSite("docs"), ...siteMenu("docs"), ...menuItem("sites.actions.webRoot")],
  },
  { id: "site-wordpress", route: "/sites", mock: { gui: true }, steps: selectSite("blog") },

  { id: "worktrees-sites", route: "/sites", mock: WORKTREES, steps: selectSite("acme-shop") },
  { id: "worktrees-inspector", route: "/sites", mock: WORKTREES, steps: selectSite(WORKTREE_READY) },
  { id: "worktrees-needs-setup", route: "/sites", mock: WORKTREES, steps: selectSite("acme-shop-agent-search") },
  {
    id: "worktrees-add",
    route: "/sites",
    mock: WORKTREES,
    dsf: 2,
    crop: "dialog",
    steps: [
      ...openAddWorktree("feature/reports"),
      { fill: "#worktree-base", value: "develop" },
      { select: '[data-testid="worktree-db"]', value: "clone-main" },
      { wait: 300 },
    ],
  },
  {
    id: "worktrees-add-kept",
    route: "/sites",
    mock: WORKTREES,
    dsf: 2,
    crop: "dialog",
    steps: [
      ...openAddWorktree("feature/search"),
      { waitFor: '[data-testid="worktree-kept"]' },
      { select: '[data-testid="worktree-db"]', value: "reuse" },
      { wait: 300 },
    ],
  },
  {
    id: "worktrees-add-progress",
    route: "/sites",
    mock: WORKTREES,
    dsf: 2,
    crop: "dialog",
    steps: [
      ...openAddWorktree("feature/reports"),
      { fill: "#worktree-base", value: "develop" },
      { select: '[data-testid="worktree-db"]', value: "clone-main" },
      { click: '[data-testid="worktree-add"]' },
      { waitFor: '[data-phase="Installing dependencies"] p.font-mono' },
      { wait: 400 },
    ],
  },
  {
    id: "worktrees-remove",
    route: "/sites",
    mock: WORKTREES,
    dsf: 2,
    crop: "dialog",
    steps: [
      ...selectSite(WORKTREE_READY),
      { click: '[data-testid="inspector-remove-worktree"]' },
      { waitFor: '[data-testid="worktree-drop"]' },
      { wait: 400 },
    ],
  },
  {
    id: "worktrees-location",
    route: "/general",
    mock: { ...WORKTREES, settings: true },
    steps: [{ scroll: '[aria-label="{t:settings.general.worktrees.location}"]', block: "center" }, { wait: 500 }],
  },

  { id: "services", route: "/services", mock: { gui: true } },
  { id: "services-compact", route: "/services", mock: { gui: true }, viewport: COMPACT_TALL, dsf: COMPACT_DSF },
  {
    id: "services-update",
    route: "/services",
    mock: { gui: true, serviceUpdates: true },
    steps: [{ click: '[data-testid="services-list"] [data-key="mysql"]' }, { waitFor: '[data-testid="service-update-banner"]' }, { wait: 500 }],
  },
  {
    id: "services-logs",
    route: "/services",
    mock: { gui: true },
    steps: [{ click: { css: "button", text: "services.logs.title", nth: 0 } }, { wait: 900 }],
  },
  {
    id: "services-reverb",
    route: "/services",
    mock: { gui: true },
    steps: [{ click: '[data-testid="services-list"] [data-key="reverb:acme-shop"]' }, { wait: 900 }],
  },
  {
    id: "services-mongodb",
    route: "/services",
    steps: [{ click: '[data-testid="services-list"] [data-key="mongodb"]' }, { wait: 1000 }],
  },
  {
    id: "services-clickhouse",
    route: "/services",
    mock: { gui: true, newEngines: true },
    steps: [{ click: '[data-testid="services-list"] [data-key="clickhouse"]' }, { wait: 1000 }],
  },
  {
    id: "services-clickhouse-ports",
    route: "/services",
    mock: { gui: true, newEngines: true },
    dsf: 2,
    crop: "dialog",
    steps: [
      { click: '[data-testid="services-list"] [data-key="clickhouse"]' },
      { wait: 600 },
      { click: { css: "button", text: "services.inspector.editPort", nth: 0 } },
      { wait: 800 },
    ],
  },
  {
    id: "services-elasticsearch",
    route: "/services",
    mock: { gui: true, newEngines: true },
    steps: [
      { click: '[data-testid="services-list"] [data-key="elasticsearch"]' },
      { wait: 800 },
      { scroll: '[data-testid="overrides-card"]', block: "center" },
      { wait: 500 },
    ],
  },
  {
    id: "services-add",
    route: "/services",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [
      { click: { css: "button", text: "services.addService", nth: 0 } },
      { wait: 800 },
      { click: '[data-type="mariadb"]' },
      { wait: 400 },
    ],
  },
  {
    id: "services-add-mongodb",
    route: "/services",
    mock: { mongoInstalled: false },
    steps: [
      { click: { css: "button", text: "services.addService", nth: 0 } },
      { wait: 800 },
      { click: '[data-type="mongodb"]' },
      { select: '[aria-label="{t:services.change.version}"]', value: "8.0.38" },
      { wait: 500 },
    ],
  },
  {
    id: "services-change-version",
    route: "/services",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [{ click: { css: "button", text: "services.inspector.change", nth: 0 } }, { wait: 800 }],
  },
  {
    id: "manage-databases",
    route: "/services",
    mock: { gui: true },
    steps: [
      { click: '[aria-label="{t:services.databases.actionsFor|name=crm}"]' },
      { waitFor: '[data-testid="snapshot-count"]' },
      { wait: 500 },
    ],
  },
  {
    id: "database-snapshots",
    route: "/services",
    mock: { gui: true },
    steps: [
      { click: '[aria-label="{t:services.databases.actionsFor|name=crm}"]' },
      { wait: 400 },
      { click: '[data-action="snapshots"]' },
      { waitFor: '[data-testid="snapshots-dialog"] [data-testid="snapshots-list"]' },
      { wait: 600 },
    ],
  },

  welcome(1),
  welcome(2),
  welcome(3),
  welcome(4),
  welcome(5),

  { id: "overview", route: "/overview", mock: { gui: true } },
  { id: "overview-daemon-down", route: "/overview", mock: { gui: true, daemon: "down" }, steps: [{ wait: 2500 }] },
  {
    id: "overview-restart",
    route: "/overview",
    mock: { gui: true },
    steps: [{ click: { css: '[data-testid="status-card"] button', text: "common.restart" } }, { wait: 600 }],
  },
  {
    id: "overview-whats-new",
    route: "/overview",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="release-toggle"]' },
      { wait: 600 },
      { scroll: '[data-testid="release-notes"]', block: "end" },
      { wait: 400 },
    ],
  },
  { id: "command-search", route: "/overview", mock: { gui: true }, steps: [{ press: "Meta+k" }, { wait: 600 }] },
  { id: "keyboard-shortcuts", route: "/overview", mock: { gui: true }, steps: [{ press: "Meta+/" }, { wait: 600 }] },
  { id: "sites-compact", route: "/sites", mock: { gui: true }, viewport: COMPACT, dsf: COMPACT_DSF },
  {
    id: "sites-compact-drawer",
    route: "/sites",
    mock: { gui: true },
    viewport: COMPACT,
    dsf: COMPACT_DSF,
    steps: [{ click: { css: '[data-site="acme-shop"] p', nth: 0 } }, { wait: 900 }],
  },
  { id: "settings", route: "/general", mock: { gui: true, settings: true } },
  {
    id: "settings-network",
    route: "/general",
    mock: { gui: true, settings: true },
    steps: [{ scroll: { css: "button", text: "networkProxy.test", nth: 0 }, block: "end" }, { wait: 500 }],
  },
  {
    id: "settings-startup",
    route: "/general",
    mock: { gui: true, settings: true },
    steps: [{ scroll: '[aria-label="{t:settings.general.startup.daemonStopOnQuitAria}"]', block: "center" }, { wait: 500 }],
  },
  {
    id: "settings-external-apps",
    route: "/general",
    mock: { gui: true, settings: true },
    steps: [{ scroll: '[data-testid="external-app-terminal"]', block: "center" }, { wait: 500 }],
  },
  {
    id: "settings-tld",
    route: "/general",
    mock: { gui: true, settings: true },
    steps: [{ scroll: '[aria-label="{t:settings.tld.inputAria}"]', block: "center" }, { wait: 500 }],
  },
  {
    id: "yerd-logs",
    route: "/general",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [{ click: { css: "button", text: "about.logs", nth: 0 } }, { wait: 900 }],
  },
  {
    id: "yerd-diagnostics",
    route: "/general",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [{ click: { css: "button", text: "about.diagnostics", nth: 0 } }, { wait: 900 }],
  },

  {
    id: "doctor",
    route: "/doctor",
    mock: ({ ftl }) => {
      const doctor = ftl("doctor");
      return {
        gui: true,
        diagnoses: [
          finding(doctor, "php_update_available", "warn", "php-update", { version: "8.3", latest: "8.3.28" }, "yerd update php 8.3"),
          finding(doctor, "resolver_backup_saved", "ok", "resolver-backup", { tld: "test", path: "/etc/resolver/test.yerd-backup" }),
        ],
      };
    },
  },
  {
    id: "doctor-permissions",
    route: "/doctor",
    mock: ({ ftl }) => {
      const doctor = ftl("doctor");
      return {
        gui: true,
        permissions: true,
        diagnoses: [
          finding(doctor, "service_failed", "fail", "service-failed", { service: "PostgreSQL" }, doctor("doctor-service-failed-remedy", { id: "postgres" })),
          finding(doctor, "fpm_pool_failed", "fail", "fpm-failed", { version: "7.4" }, doctor("doctor-fpm-failed-remedy", { version: "7.4" })),
          finding(doctor, "ca_not_trusted", "warn", "ca-not-trusted"),
          finding(doctor, "resolver_not_installed", "warn", "resolver-missing", { tld: "test", addr: "127.0.0.1:5353" }),
        ],
      };
    },
    steps: [{ click: '[data-key="perm:trust"]' }, { wait: 600 }],
  },
  {
    id: "overview-start-failed",
    route: "/overview",
    mock: { gui: true, daemon: "down", startFails: true },
    steps: [{ wait: 2500 }, { click: { css: "button", text: "daemon.hero.start" } }, { wait: 1200 }],
  },

  { id: "php", route: "/php", mock: { gui: true } },
  { id: "php-compact", route: "/php", mock: { gui: true }, viewport: COMPACT, dsf: COMPACT_DSF },
  {
    id: "php-shared-defaults",
    route: "/php",
    mock: { gui: true },
    steps: [{ click: '[data-testid="php-list"] [data-key="shared"]' }, { wait: 700 }],
  },
  {
    id: "php-version-settings",
    route: "/php",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="php-list"] [data-key="8.3"]' },
      { wait: 700 },
      { fill: '[id="set-8.3-max_children"]', value: "24" },
      { wait: 400 },
    ],
  },
  {
    id: "php-add-extension",
    route: "/php",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [
      { click: { css: '[data-testid="extensions-card"] button', text: "phpVersionPanel.addExtension", visible: true } },
      { wait: 600 },
      { fill: "#ext-path", value: "/opt/homebrew/lib/php/pecl/20240924/swoole.so" },
      { fill: "#ext-name", value: "swoole" },
      { wait: 300 },
    ],
  },
  {
    id: "php-install",
    route: "/php",
    mock: { gui: true },
    viewport: TALL,
    dsf: 2,
    crop: "dialog",
    steps: [{ click: '[data-testid="install-php"]' }, { wait: 900 }, { click: '[data-version="8.1"]' }, { wait: 400 }],
  },

  {
    id: "xdebug-settings",
    route: "/php",
    mock: { gui: true },
    steps: [{ scroll: { css: '[data-testid="xdebug-section"]', nth: 0 }, block: "end" }, { wait: 500 }],
  },

  { id: "node-versions", route: "/node", mock: { gui: true } },
  {
    id: "node-install",
    route: "/node",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [{ click: '[data-testid="node-install-open"]' }, { wait: 1000 }],
  },
  {
    id: "node-newsite-version",
    route: "/sites",
    mock: createMock("laravel", "running", { gui: true }),
    steps: [
      ...openOptions("laravel", "storefront"),
      { click: '[data-kit="vue"]' },
      { select: '[aria-label="{t:siteCreate.laravel.nodeVersion}"]', labelContains: "22.21.0" },
      { wait: 400 },
    ],
  },
  { id: "node-site-selectversion", route: "/sites", mock: { gui: true }, steps: selectSite("api") },

  { id: "tooling", route: "/tooling", mock: { gui: true, toolUpdates: true } },
  {
    id: "tooling-install-log",
    route: "/tooling",
    mock: { gui: true, toolUpdates: true },
    dsf: 2,
    crop: "dialog",
    steps: [{ click: { css: '[data-testid="tool-tile-composer"] button', text: "common.update" } }, { wait: 1500 }],
  },

  {
    id: "mail",
    route: "/mail",
    mock: { gui: true },
    steps: [{ click: '[data-testid="mail-inbox"] [data-id="m1"]' }, { wait: 1200 }],
  },
  { id: "mail-compact", route: "/mail", mock: { gui: true }, viewport: COMPACT_TALL, dsf: COMPACT_DSF },
  {
    id: "mail-headers",
    route: "/mail",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="mail-inbox"] [data-id="m1"]' },
      { wait: 1000 },
      { click: { css: '[role="tab"]', text: "mail.reader.headers" } },
      { wait: 500 },
    ],
  },
  {
    id: "mail-html",
    route: "/mail",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="mail-inbox"] [data-id="m1"]' },
      { wait: 1000 },
      { click: { css: '[role="tab"]', text: "mail.reader.html" } },
      { wait: 500 },
    ],
  },
  {
    id: "mail-preview-scheme",
    route: "/mail",
    mock: { gui: true, mailScheme: "opposite" },
    steps: [{ click: '[data-testid="mail-inbox"] [data-id="m4"]' }, { waitFor: '[data-testid="preview-scheme"]' }, { wait: 1200 }],
  },
  {
    id: "mail-setup",
    route: "/mail",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="mail-inbox"] [data-id="m1"]' },
      { wait: 1000 },
      { click: { css: "button", text: "mail.view.setup" } },
      { wait: 700 },
      { fill: "#mail-from-name", value: "Acme Shop" },
      { fill: "#mail-from-address", value: "orders@acme-shop.test" },
      { wait: 300 },
    ],
  },
  {
    id: "mails",
    route: "/mails-viewer",
    mock: { gui: true, window: "mails" },
    viewport: POPOUT,
    steps: [{ click: '[data-id="m2"]' }, { wait: 1200 }],
  },

  {
    id: "tray-panel",
    route: "/tray-panel",
    mock: { gui: true, window: "tray-panel", trayRecent: ["acme-shop", "portal"] },
    viewport: { width: 360, height: 480 },
    dsf: 2,
    steps: [{ wait: 800 }],
  },

  {
    id: "proxies",
    route: "/proxies",
    mock: { gui: true },
    steps: [{ click: '[data-testid="proxies-list"] [data-key="proxy:account"]' }, { wait: 800 }],
  },
  {
    id: "proxies-edit",
    route: "/proxies",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="proxies-list"] [data-key="proxy:account"]' },
      { wait: 800 },
      { click: { css: "button", text: "common.edit", nth: 0 } },
      { wait: 500 },
      { fill: { css: '[role="dialog"] input', nth: 0 }, value: "127.0.0.1:48088" },
      { wait: 300 },
    ],
  },
  {
    id: "proxies-header-dialog",
    route: "/proxies",
    mock: { gui: true },
    steps: [
      { click: '[data-testid="proxies-list"] [data-key="proxy:account"]' },
      { wait: 800 },
      { click: { css: "button", text: "sites.headers.add", nth: 0 } },
      { wait: 500 },
      { fill: { css: '[role="dialog"] input', nth: 0 }, value: "Access-Control-Max-Age" },
      { fill: { css: '[role="dialog"] input', nth: 1 }, value: "86400" },
      { wait: 300 },
    ],
  },
  {
    id: "proxies-new",
    route: "/proxies",
    mock: { gui: true },
    dsf: 2,
    crop: "dialog",
    steps: [
      { click: { css: "button", text: "proxies.newProxy", nth: 0 } },
      { wait: 600 },
      { click: '[role="dialog"] [data-mode="path"]' },
      { wait: 300 },
      { select: "#proxy-site", value: "invoicing" },
      { fill: "#proxy-prefix", value: "/app" },
      { fill: "#proxy-url", value: "127.0.0.1:8081" },
      { wait: 400 },
    ],
  },

  {
    id: "share",
    route: "/integrations",
    mock: { gui: true, shares: true },
    steps: [{ click: '[data-key="cloudflare:quick:acme-shop"]' }, { wait: 800 }],
  },
  {
    id: "share-site",
    route: "/sites",
    mock: { gui: true },
    keepMouse: true,
    steps: [
      ...selectSite("marketing"),
      ...siteMenu("marketing"),
      { hover: { css: '[role="menuitem"]', text: "sites.actions.share", nth: 0 } },
      { wait: 400 },
    ],
  },
  {
    id: "share-new",
    route: "/integrations",
    mock: { gui: true, shares: true },
    dsf: 2,
    crop: "dialog",
    steps: [
      { click: { css: "button", text: "integrations.shareSite", nth: 0 } },
      { wait: 700 },
      { click: '[role="dialog"] [aria-label="{t:share.columns.site}"]' },
      { wait: 300 },
      { click: { css: '[role="option"]:has(span:text-is("portal"))', nth: 0 } },
      { wait: 300 },
      { click: '[role="dialog"] [data-provider="ngrok"]' },
      { wait: 500 },
    ],
  },
  {
    id: "lan",
    route: "/lan",
    mock: { gui: true, lan: true },
    viewport: { width: 1312, height: 1200 },
    steps: [{ click: '[data-action="mint"]' }, { waitFor: '[data-testid="lan-setup-command"]' }, { wait: 500 }],
  },
  { id: "share-setup", route: "/integrations", mock: { gui: true, shares: true }, dsf: 2, crop: "dialog", steps: openProviders("cloudflare") },
  { id: "share-providers-ngrok", route: "/integrations", mock: { gui: true, shares: true }, dsf: 2, crop: "dialog", steps: openProviders("ngrok") },
  { id: "share-providers-zrok", route: "/integrations", mock: { gui: true, shares: true }, dsf: 2, crop: "dialog", steps: openProviders("zrok") },
];
