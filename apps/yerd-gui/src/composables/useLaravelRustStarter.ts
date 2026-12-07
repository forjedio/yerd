import { computed, reactive, ref } from "vue";

import { t } from "@/i18n";
import type { SiteBasicsForm } from "@/composables/useSiteBasics";
import type { StarterContext, StarterModel } from "@/composables/useSiteStarters";
import type { PrereqRow } from "@/composables/useToolPrereqs";
import type { CreateSiteSpec, LaravelRustDatabase } from "@/ipc/types";

/** The daemon's phase names for a Laravel Rust or Go create job, in order. */
export const PHASES = [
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

/** `text` with its first character upper-cased, for notes joined from lower-case parts. */
export function capitalise(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** The Laravel CLI's app-name rule: a letter, then letters, digits or `-` (Yerd site names allow no `_`). */
export const APP_NAME = /^[a-z](?:[a-z0-9-]{0,61}[a-z0-9])?$/i;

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
 * job when missing. An older Rust is updated in place with
 * `rustup update stable`, through the same tool install the daemon runs.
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
  const needsUpdate = computed(() => hasRustup.value && !ready.value);
  /** Set once an update succeeded in this dialog, so a Rust still too old points at the default. */
  const updated = ref(false);

  const sub = computed(() => {
    const version = rustcVersion.value;
    if (!hasRustup.value || ready.value) return t("siteCreate.rust.sub");
    if (!version) return t("siteCreate.rust.noDefault");
    if (updated.value) return t("siteCreate.rust.stillOld", { version });
    return t("siteCreate.rust.old", { version });
  });

  /** Installs rustup when it is missing, else updates its stable toolchain. */
  async function installRust(): Promise<boolean> {
    const updating = needsUpdate.value;
    const ok = await prereqs.installTool(
      "rustup",
      updating ? t("siteCreate.rust.updateFailed") : undefined,
    );
    if (ok && updating) updated.value = true;
    return ok && ready.value;
  }

  const prereqRows = computed<PrereqRow[]>(() => [
    {
      id: "rustup",
      label: "Rust",
      sub: sub.value,
      ok: ready.value,
      install: installRust,
      actionLabel: needsUpdate.value ? t("siteCreate.rust.update") : undefined,
      busyLabel: needsUpdate.value ? t("siteCreate.app.updating") : undefined,
    },
  ]);

  function installAll(): Promise<void> {
    return prereqs.installAll(async () => ready.value || installRust());
  }

  const optionsValid = computed(() => APP_NAME.test(basics.name.trim()));

  /** The `laravel new` line the job will run, for the "What Yerd will do" strip. */
  const command = computed(
    () => `laravel new ${basics.name.trim().toLowerCase() || "name"} --rust`,
  );

  /** Every command the job will run, in order, for the "What Yerd will do" strip. */
  const commands = computed(() => [command.value, "laravel migrate"]);

  const note = computed(() =>
    capitalise(
      [
        prereqs.available("node") ? null : t("siteCreate.app.installsNode"),
        prereqs.tools.find((tool) => tool.id === "laravel-cli")?.installed
          ? null
          : t("siteCreate.app.downloadsCli"),
      ]
        .filter((p): p is string => p !== null)
        .join(", "),
    ),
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
    updated.value = false;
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
    get prereqSummary() {
      return t("siteCreate.rust.summary");
    },
    ready,
    installAll,
    optionsValid,
    buildSpec,
    doneSummary: computed(
      () => `Laravel Rust · ${LARAVEL_RUST_DATABASE_LABELS[form.database]}`,
    ),
    reset,
  };

  return Object.assign(model, { form, command, commands, note });
}

/** The Laravel Rust starter as the New site dialog holds it. */
export type LaravelRustStarter = ReturnType<typeof useLaravelRustStarter>;
