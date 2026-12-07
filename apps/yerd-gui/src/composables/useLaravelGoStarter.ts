import { computed, reactive } from "vue";

import { t } from "@/i18n";
import {
  APP_NAME,
  capitalise,
  LARAVEL_RUST_DATABASE_LABELS,
  PHASES,
} from "@/composables/useLaravelRustStarter";
import type { SiteBasicsForm } from "@/composables/useSiteBasics";
import type { StarterContext, StarterModel } from "@/composables/useSiteStarters";
import type { PrereqRow } from "@/composables/useToolPrereqs";
import type { CreateSiteSpec, LaravelRustDatabase } from "@/ipc/types";
import { foundButUnusable } from "@/lib/tooling";

/**
 * Whether a `go version` version such as `1.27.4` is 1.27 or newer, as the
 * daemon decides it: a pre-release of 1.27 itself (`1.27rc1`) does not count.
 */
export function goMeetsMinimum(version: string | null | undefined): boolean {
  const match = /^(\d+)\.(\d+)(.*)$/.exec(version?.trim() ?? "");
  if (!match) return false;
  const major = Number(match[1]);
  const minor = Number(match[2]);
  const prerelease = /^[a-z]/i.test(match[3] ?? "");
  if (major !== 1) return major > 1;
  return prerelease ? minor > 27 : minor >= 27;
}

/** Whether a Laravel CLI version such as `0.5.0` is 0.5.0 or newer (pre-releases don't count). */
export function laravelCliAtLeast050(version: string | null | undefined): boolean {
  const match = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(version?.trim() ?? "");
  if (!match) return false;
  const [major, minor] = [Number(match[1]), Number(match[2])];
  return major > 0 || minor >= 5;
}

/**
 * The Laravel Go starter: `laravel new <name> --go` via the official Laravel
 * CLI, wired to SQLite, PostgreSQL or MySQL. The site runs its own Go server, so
 * there is no PHP choice. It needs Go 1.27 or newer (the daemon checks Yerd's
 * Go first, then the one on the user's PATH, the same order this mirrors) and a
 * Laravel CLI of 0.5.0 or newer once one is installed; Node is installed by the
 * job when missing.
 */
export function useLaravelGoStarter(basics: SiteBasicsForm, ctx: StarterContext) {
  const prereqs = ctx.prereqs;
  const form = reactive({ database: "sqlite" as LaravelRustDatabase });

  const go = computed(() => prereqs.tools.find((t) => t.id === "go"));
  const goReady = computed(() => {
    const tool = go.value;
    if (!tool) return false;
    return tool.installed ? goMeetsMinimum(tool.version) : !!tool.external;
  });
  const goNeedsUpdate = computed(() => !!go.value?.installed && !goReady.value);

  const goSub = computed(() => {
    const tool = go.value;
    if (!tool || goReady.value) return "Go 1.27+";
    if (tool.installed) {
      return t("siteCreate.go.old", { version: tool.version ?? t("siteCreate.go.versionUnknown") });
    }
    if (foundButUnusable(tool)) {
      return t("siteCreate.go.old", {
        version: tool.external_version ?? t("siteCreate.go.versionUnknown"),
      });
    }
    return "Go 1.27+";
  });

  async function installGo(): Promise<boolean> {
    const ok = await prereqs.installTool(
      "go",
      goNeedsUpdate.value ? t("siteCreate.go.updateFailed") : undefined,
    );
    return ok && goReady.value;
  }

  const cli = computed(() => prereqs.tools.find((t) => t.id === "laravel-cli"));
  /** Not installed is fine: the job downloads the latest on first use. */
  const cliOk = computed(() => !cli.value?.installed || laravelCliAtLeast050(cli.value.version));

  const cliSub = computed(() => {
    const tool = cli.value;
    if (!tool?.installed) return t("siteCreate.go.cliFirstUse");
    const version = tool.version ?? t("siteCreate.go.versionUnknown");
    return cliOk.value ? `Laravel CLI ${version}` : t("siteCreate.go.cliOld", { version });
  });

  async function updateCli(): Promise<boolean> {
    const ok = await prereqs.installTool("laravel-cli", t("siteCreate.go.cliUpdateFailed"));
    return ok && cliOk.value;
  }

  const ready = computed(() => goReady.value && cliOk.value);

  const prereqRows = computed<PrereqRow[]>(() => [
    {
      id: "go",
      label: "Go",
      sub: goSub.value,
      ok: goReady.value,
      install: installGo,
      actionLabel: goNeedsUpdate.value ? t("siteCreate.go.update") : t("siteCreate.go.install"),
      busyLabel: goNeedsUpdate.value ? t("siteCreate.app.updating") : undefined,
    },
    {
      id: "laravel-cli",
      label: "Laravel CLI",
      sub: cliSub.value,
      ok: cliOk.value,
      okLabel: cli.value?.installed ? undefined : t("siteCreate.go.cliReady"),
      install: updateCli,
      actionLabel: t("siteCreate.go.cliUpdate"),
      busyLabel: t("siteCreate.app.updating"),
    },
  ]);

  function installAll(): Promise<void> {
    return prereqs.installAll(
      async () => (goReady.value || (await installGo())) && (cliOk.value || (await updateCli())),
    );
  }

  const optionsValid = computed(() => APP_NAME.test(basics.name.trim()));

  /** The `laravel new` line the job will run. */
  const command = computed(
    () => `laravel new ${basics.name.trim().toLowerCase() || "name"} --go`,
  );

  /** Every command the job will run, in order, for the "What Yerd will do" strip. */
  const commands = computed(() => [
    command.value,
    ...(form.database !== "postgres" ? ["go mod tidy"] : []),
    "laravel migrate",
  ]);

  const note = computed(() =>
    capitalise(
      [
        prereqs.available("node") ? null : t("siteCreate.app.installsNode"),
        cli.value?.installed ? null : t("siteCreate.app.downloadsCli"),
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
      framework: { framework: "laravel_go", options: { database: form.database } },
    };
  }

  function reset(): void {
    form.database = "sqlite";
  }

  const model: StarterModel = {
    id: "laravel_go",
    label: "Laravel Go",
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
      return t("siteCreate.go.summary");
    },
    ready,
    installAll,
    optionsValid,
    buildSpec,
    doneSummary: computed(() => `Laravel Go · ${LARAVEL_RUST_DATABASE_LABELS[form.database]}`),
    reset,
  };

  return Object.assign(model, { form, command, commands, note });
}

/** The Laravel Go starter as the New site dialog holds it. */
export type LaravelGoStarter = ReturnType<typeof useLaravelGoStarter>;
