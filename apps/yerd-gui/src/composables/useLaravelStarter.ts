import { computed, reactive, ref, watch } from "vue";

import { t } from "@/i18n";
import { useResource } from "@/composables/useResource";
import type { SiteBasicsForm } from "@/composables/useSiteBasics";
import { preferredPhp, type StarterContext, type StarterModel } from "@/composables/useSiteStarters";
import type { PrereqRow } from "@/composables/useToolPrereqs";
import { useToast } from "@/composables/useToast";
import { listNode } from "@/ipc/client";
import type {
  AuthProvider,
  CreateSiteSpec,
  Database,
  JsRuntime,
  LaravelOptions,
  StarterKit,
  StarterKitTag,
  Testing,
} from "@/ipc/types";
import { laravelCommand } from "@/lib/createSite";
import { joinWithAnd } from "@/lib/utils";
import { phpVersionInRange } from "@/lib/phpVersion";

const PHASES = ["Preflight", "Scaffolding", "Registering", "Done"];

/** The starter kit tiles of the Options step; translated labels are getters, read at render time. */
export const KIT_OPTIONS: { value: StarterKitTag | "community"; label: string; hint: string }[] = [
  {
    value: "none",
    get label() {
      return t("siteCreate.laravel.kitNone");
    },
    get hint() {
      return t("siteCreate.laravel.kitNoneHint");
    },
  },
  { value: "react", label: "React", hint: "Inertia + TS" },
  { value: "vue", label: "Vue", hint: "Inertia + TS" },
  { value: "livewire", label: "Livewire", hint: "Blade + PHP" },
  { value: "svelte", label: "Svelte", hint: "Inertia + TS" },
  {
    value: "community",
    get label() {
      return t("siteCreate.laravel.kitCommunity");
    },
    hint: "--using <package>",
  },
];

/** Display names of the Database choices. */
export const DATABASE_LABELS: Record<Database, string> = {
  sqlite: "SQLite",
  mysql: "MySQL",
  mariadb: "MariaDB",
  pgsql: "PostgreSQL",
  sqlsrv: "SQL Server",
};

/**
 * Tools each frontend choice needs, mirroring the daemon's js_runtime_tools. pnpm
 * also needs Node because its build runs Vite with node.
 */
const JS_RUNTIME_TOOLS: Record<JsRuntime, { id: string; name: string }[]> = {
  npm: [{ id: "node", name: "Node" }],
  bun: [{ id: "bun", name: "Bun" }],
  pnpm: [
    { id: "node", name: "Node" },
    { id: "pnpm", name: "pnpm" },
  ],
  skip: [],
};

/** The Laravel installer only supports this window; anything outside it is hidden
 *  from the picker rather than offered and then failing mid-create. */
const LARAVEL_MIN_PHP = "8.3";
const LARAVEL_MAX_PHP = "8.5";

/**
 * The Laravel starter: kit, auth, testing, database, frontend runtime, Node,
 * git and Boost options, plus the `laravel new` command preview and the toolchain
 * gate (PHP 8.3-8.5, Composer, the Laravel installer). No authentication is only
 * offered for the official kits (the installer ignores it with `--using`), and it
 * drops teams and class components, which the blank kits have no variant for.
 */
export function useLaravelStarter(basics: SiteBasicsForm, ctx: StarterContext) {
  const toast = useToast();
  const prereqs = ctx.prereqs;

  const form = reactive({
    communityPackage: "",
    auth: "laravel" as AuthProvider,
    livewireClassComponents: false,
    teams: false,
    js: "npm" as JsRuntime,
    testing: "pest" as Testing,
    database: "sqlite" as Database,
    git: true,
    boost: false,
    node: "",
  });

  const kitChoice = ref<StarterKitTag | "community">("none");
  const isJsKit = computed(
    () => ["react", "vue", "svelte"].includes(kitChoice.value) || kitChoice.value === "community",
  );
  const isLivewire = computed(() => kitChoice.value === "livewire");
  const hasAuthKit = computed(() => kitChoice.value !== "none");
  const offersNoAuth = computed(() => hasAuthKit.value && kitChoice.value !== "community");
  const noAuth = computed(() => offersNoAuth.value && form.auth === "none");
  watch(kitChoice, (kit) => {
    if (kit === "community" && form.auth === "none") form.auth = "laravel";
  });
  /** Yerd's Node releases, newest first; shares the Node page's cache. */
  const { data: nodeData, refresh: reloadNode } = useResource("node", listNode, {
    immediate: false,
  });
  const nodeReleases = computed(() => nodeData.value ?? []);

  /** npm and pnpm run on Node, and Bun builds often call Node tools too. */
  const usesNode = computed(() => form.js !== "skip");

  /** Only worth asking with two or more Yerd releases: otherwise the job uses the
   *  only release, or the system Node, exactly as it would by default. */
  const showNodePicker = computed(() => usesNode.value && nodeReleases.value.length > 1);

  const nodeOptions = computed(() => {
    const current = nodeReleases.value.find((r) => r.default);
    return [
      {
        value: "",
        label: current
          ? t("siteCreate.laravel.nodeDefaultVersion", { version: current.version })
          : t("siteCreate.laravel.nodeDefault"),
      },
      ...nodeReleases.value.map((r) => ({ value: r.version, label: `Node ${r.version}` })),
    ];
  });

  const stackValid = computed(
    () => kitChoice.value !== "community" || form.communityPackage.trim() !== "",
  );

  function supportsPhp(v: string): boolean {
    return phpVersionInRange(v, LARAVEL_MIN_PHP, LARAVEL_MAX_PHP);
  }
  const supportedPhpVersions = computed(() => ctx.phpVersions().filter(supportsPhp));

  /** Building the managed Laravel installer needs Yerd's own Composer; an external one can't. */
  const managedComposer = computed(() => prereqs.managed("composer"));
  const needsComposer = computed(() => !prereqs.available("composer"));
  const needsInstaller = computed(() => !prereqs.available("laravel"));
  const noSupportedPhp = computed(() => supportedPhpVersions.value.length === 0);
  /** The daemon installs these during the job when missing, so they never block the dialog. */
  const autoInstallLabel = computed(() => {
    const missing = JS_RUNTIME_TOOLS[form.js].filter((tool) => !prereqs.available(tool.id));
    return missing.length ? joinWithAnd(missing.map((tool) => tool.name)) : null;
  });
  const ready = computed(
    () => !noSupportedPhp.value && !needsComposer.value && !needsInstaller.value,
  );

  function installPhp(): Promise<boolean> {
    return prereqs.installPhp(
      supportsPhp,
      t("siteCreate.php.noneRange", { min: LARAVEL_MIN_PHP, max: LARAVEL_MAX_PHP }),
    );
  }

  const prereqRows = computed<PrereqRow[]>(() => [
    {
      id: "php",
      label: "PHP",
      sub:
        noSupportedPhp.value && ctx.phpVersions().length > 0
          ? t("siteCreate.php.installedNotRange", { min: LARAVEL_MIN_PHP, max: LARAVEL_MAX_PHP })
          : t("siteCreate.php.runtimeRange", { min: LARAVEL_MIN_PHP, max: LARAVEL_MAX_PHP }),
      ok: !noSupportedPhp.value,
      install: installPhp,
    },
    {
      id: "composer",
      label: "Composer",
      sub: t("siteCreate.composer.dependencyManager"),
      ok: !needsComposer.value,
      install: () => prereqs.installTool("composer"),
    },
    {
      id: "laravel",
      label: t("siteCreate.laravel.installer"),
      sub: "laravel new",
      ok: !needsInstaller.value,
      install: () => prereqs.installTool("laravel"),
      blockedReason: managedComposer.value
        ? undefined
        : t("siteCreate.laravel.installerBlocked"),
    },
  ]);

  /** PHP, then Composer, then the installer, which only Yerd's own Composer can build. */
  function installAll(): Promise<void> {
    return prereqs.installAll(async () => {
      if (noSupportedPhp.value && !(await installPhp())) return false;
      if (needsComposer.value && !(await prereqs.installTool("composer"))) return false;
      if (needsInstaller.value) {
        if (!managedComposer.value) {
          toast.error(
            t("siteCreate.laravel.installerFailed"),
            t("siteCreate.laravel.installerFailedDetail"),
          );
          return false;
        }
        if (!(await prereqs.installTool("laravel"))) return false;
      }
      return true;
    });
  }

  /** Every kit ships a Vite build, so the frontend choice applies to all of them. */
  function buildOptions(): LaravelOptions {
    const kit: StarterKit =
      kitChoice.value === "community"
        ? { community: form.communityPackage.trim() }
        : (kitChoice.value as StarterKitTag);
    return {
      starter_kit: kit,
      auth: noAuth.value || (hasAuthKit.value && form.auth !== "none") ? form.auth : "laravel",
      livewire_class_components: isLivewire.value && !noAuth.value && form.livewireClassComponents,
      teams: hasAuthKit.value && !noAuth.value && form.teams,
      testing: form.testing,
      database: form.database,
      js: form.js,
      git: form.git,
      boost: form.boost,
      ...(showNodePicker.value && form.node ? { node: form.node } : {}),
    };
  }

  function buildSpec(): CreateSiteSpec {
    return {
      name: basics.name.trim(),
      parent_dir: basics.location,
      php: basics.php,
      secure: basics.secure,
      framework: { framework: "laravel", options: buildOptions() },
    };
  }

  /** The `laravel new` line the job will run, for the "What Yerd will do" strip. */
  const command = computed(() =>
    laravelCommand(basics.name.trim().toLowerCase() || "name", buildOptions()),
  );

  /** The Node release a build will use: the pick, else Yerd's default release. */
  const buildNode = computed(() => {
    if (!usesNode.value) return null;
    if (showNodePicker.value && form.node) return form.node;
    return nodeReleases.value.find((r) => r.default)?.version ?? null;
  });

  /** "Installs Node and pnpm, builds with Node 22.11.0, serves on PHP 8.5", minus absent parts. */
  const note = computed(() => {
    const parts = [
      autoInstallLabel.value
        ? t("siteCreate.laravel.noteInstalls", { tools: autoInstallLabel.value })
        : null,
      buildNode.value ? t("siteCreate.laravel.noteBuilds", { version: buildNode.value }) : null,
      basics.php ? t("siteCreate.laravel.noteServes", { php: basics.php }) : null,
    ].filter((p): p is string => p !== null);
    const text = parts.join(", ");
    return text ? text.charAt(0).toUpperCase() + text.slice(1) : "";
  });

  const doneSummary = computed(() => {
    const kit = KIT_OPTIONS.find((k) => k.value === kitChoice.value);
    return [
      "Laravel",
      kitChoice.value === "none" ? null : (kit?.label ?? null),
      form.testing === "pest" ? "Pest" : "PHPUnit",
      DATABASE_LABELS[form.database],
      `PHP ${basics.php}`,
    ]
      .filter((p): p is string => p !== null)
      .join(" · ");
  });

  function reset(): void {
    kitChoice.value = "none";
    form.communityPackage = "";
    form.auth = "laravel";
    form.livewireClassComponents = false;
    form.teams = false;
    form.js = "npm";
    form.testing = "pest";
    form.database = "sqlite";
    form.git = true;
    form.boost = false;
    form.node = "";
    void reloadNode();
  }

  const model: StarterModel = {
    id: "laravel",
    label: "Laravel",
    phases: PHASES,
    supportsPhp,
    preferredPhp: () => preferredPhp(ctx.phpVersions(), ctx.defaultPhp(), supportsPhp),
    phpLabel: (v) => v,
    phpHint: () =>
      t("siteCreate.php.hintRange", { label: "Laravel", min: LARAVEL_MIN_PHP, max: LARAVEL_MAX_PHP }),
    get noPhpText() {
      return t("siteCreate.php.noSupported");
    },
    prereqRows,
    get prereqSummary() {
      return t("siteCreate.laravel.summary");
    },
    ready,
    installAll,
    optionsValid: stackValid,
    buildSpec,
    doneSummary,
    reset,
  };

  return Object.assign(model, {
    form,
    kitChoice,
    isJsKit,
    isLivewire,
    hasAuthKit,
    offersNoAuth,
    noAuth,
    showNodePicker,
    nodeOptions,
    autoInstallLabel,
    command,
    note,
  });
}

/** The Laravel starter as the New site dialog holds it. */
export type LaravelStarter = ReturnType<typeof useLaravelStarter>;
