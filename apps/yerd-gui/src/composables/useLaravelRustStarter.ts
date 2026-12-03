import { computed, reactive } from "vue";

import type { SiteBasicsForm } from "@/composables/useSiteBasics";
import type { StarterContext, StarterModel } from "@/composables/useSiteStarters";
import type { PrereqRow } from "@/composables/useToolPrereqs";
import type { CreateSiteSpec, LaravelRustDatabase } from "@/ipc/types";

const PHASES = [
  "Preflight",
  "Provisioning database",
  "Scaffolding",
  "Configuring",
  "Migrating",
  "Registering",
  "Done",
];

/** Display names of the Database choices. */
export const LARAVEL_RUST_DATABASE_LABELS: Record<LaravelRustDatabase, string> = {
  sqlite: "SQLite",
  postgres: "PostgreSQL",
  mysql: "MySQL",
};

/** The Laravel CLI's app-name rule: a letter, then letters, digits or `-` (Yerd site names allow no `_`). */
const APP_NAME = /^[a-z](?:[a-z0-9-]{0,61}[a-z0-9])?$/i;

/** Whether a `rustc` version such as `1.100.1` or `1.99.0-nightly` is 1.99 or newer. */
export function rustAtLeast199(version: string | null | undefined): boolean {
  const match = /^(\d+)\.(\d+)/.exec(version?.trim() ?? "");
  if (!match) return false;
  const major = Number(match[1]);
  const minor = Number(match[2]);
  return major > 1 || (major === 1 && minor >= 99);
}

/**
 * The Laravel Rust starter: `laravel new <name> --rust` via the official Laravel
 * CLI (the daemon downloads it on first use), wired to SQLite, PostgreSQL or
 * MySQL. The site runs its own Rust server, so there is no PHP choice; the only
 * prerequisite is rustup with Rust 1.99 or newer, and Node is installed by the
 * job when missing.
 */
export function useLaravelRustStarter(basics: SiteBasicsForm, ctx: StarterContext) {
  const prereqs = ctx.prereqs;
  const form = reactive({ database: "sqlite" as LaravelRustDatabase });

  const rustup = computed(() => prereqs.tools.find((t) => t.id === "rustup"));
  const hasRustup = computed(() => prereqs.available("rustup"));
  const rustcVersion = computed(
    () => rustup.value?.components?.find((c) => c.name === "rustc")?.version ?? null,
  );
  const ready = computed(() => hasRustup.value && rustAtLeast199(rustcVersion.value));

  const blockedReason = computed(() => {
    if (!hasRustup.value) return undefined;
    if (!rustcVersion.value) return "rustup has no default toolchain: run `rustup default stable`";
    if (!rustAtLeast199(rustcVersion.value)) {
      return `Rust ${rustcVersion.value} is older than 1.99: run \`rustup update stable\``;
    }
    return undefined;
  });

  const prereqRows = computed<PrereqRow[]>(() => [
    {
      id: "rustup",
      label: "Rust",
      sub: "rustup, Rust 1.99+",
      ok: ready.value,
      install: () => prereqs.installTool("rustup"),
      blockedReason: blockedReason.value,
    },
  ]);

  /** Installs rustup only when it is missing; an old Rust is the user's to update. */
  function installAll(): Promise<void> {
    return prereqs.installAll(async () => {
      if (hasRustup.value) return ready.value;
      return prereqs.installTool("rustup");
    });
  }

  const optionsValid = computed(() => APP_NAME.test(basics.name.trim()));

  /** The `laravel new` line the job will run, for the "What Yerd will do" strip. */
  const command = computed(
    () => `laravel new ${basics.name.trim().toLowerCase() || "name"} --rust`,
  );

  const note = computed(() =>
    [
      prereqs.available("node") ? null : "Installs Node",
      "downloads the Laravel CLI on first use",
    ]
      .filter((p): p is string => p !== null)
      .join(", ")
      .replace(/^d/, "D"),
  );

  function buildSpec(): CreateSiteSpec {
    return {
      name: basics.name.trim(),
      parent_dir: basics.location,
      php: basics.php,
      secure: basics.secure,
      framework: { framework: "laravel_rust", options: { database: form.database } },
    };
  }

  function reset(): void {
    form.database = "sqlite";
  }

  const model: StarterModel = {
    id: "laravel_rust",
    label: "Laravel Rust",
    usesPhp: false,
    get phases() {
      return form.database === "sqlite"
        ? PHASES.filter((p) => p !== "Provisioning database")
        : PHASES;
    },
    supportsPhp: () => true,
    preferredPhp: () => ctx.defaultPhp() || ctx.phpVersions()[0] || "8.4",
    phpLabel: (v) => v,
    phpHint: () => "",
    noPhpText: "",
    prereqRows,
    prereqSummary: "Creating a Laravel Rust site needs Rust 1.99 or newer (rustup).",
    ready,
    installAll,
    optionsValid,
    buildSpec,
    doneSummary: computed(
      () => `Laravel Rust · ${LARAVEL_RUST_DATABASE_LABELS[form.database]}`,
    ),
    reset,
  };

  return Object.assign(model, { form, command, note });
}

/** The Laravel Rust starter as the New site dialog holds it. */
export type LaravelRustStarter = ReturnType<typeof useLaravelRustStarter>;
