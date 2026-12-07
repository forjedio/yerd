/**
 * Shared metadata and pure helpers for the PHP settings UI: the allowlisted
 * settings' form fields (used by the global card and each per-version panel)
 * and the inherit/override logic for per-version configuration. The daemon is
 * the validation authority; the checks here only power inline hints.
 */

import { t } from "@/i18n";
import type { XdebugMode, XdebugSettings, XdebugStart } from "@/ipc/types";

/** One text-input setting of the daemon's allowlist. */
export interface TextSetting {
  key: string;
  label: string;
  placeholder: string;
  hint: string;
  /** A faint suffix drawn inside the field. */
  unit?: "sec";
}

/** Text-input settings of the daemon's fixed allowlist (all but display_errors). */
export const TEXT_SETTINGS: readonly TextSetting[] = [
  {
    key: "memory_limit",
    get label() {
      return t("php.settings.memoryLimit.label");
    },
    placeholder: "512M",
    get hint() {
      return t("php.settings.memoryLimit.hint");
    },
  },
  {
    key: "max_execution_time",
    get label() {
      return t("php.settings.maxExecutionTime.label");
    },
    placeholder: "60",
    unit: "sec",
    get hint() {
      return t("php.settings.maxExecutionTime.hint");
    },
  },
  {
    key: "max_input_time",
    get label() {
      return t("php.settings.maxInputTime.label");
    },
    placeholder: "60",
    unit: "sec",
    get hint() {
      return t("php.settings.maxInputTime.hint");
    },
  },
  {
    key: "max_file_uploads",
    get label() {
      return t("php.settings.maxFileUploads.label");
    },
    placeholder: "20",
    get hint() {
      return t("php.settings.maxFileUploads.hint");
    },
  },
  {
    key: "upload_max_filesize",
    get label() {
      return t("php.settings.uploadMaxFilesize.label");
    },
    placeholder: "100M",
    get hint() {
      return t("php.settings.uploadMaxFilesize.hint");
    },
  },
  {
    key: "post_max_size",
    get label() {
      return t("php.settings.postMaxSize.label");
    },
    placeholder: "100M",
    get hint() {
      return t("php.settings.postMaxSize.hint");
    },
  },
  {
    key: "error_reporting",
    get label() {
      return t("php.settings.errorReporting.label");
    },
    placeholder: "E_ALL",
    get hint() {
      return t("php.settings.errorReporting.hint");
    },
  },
];

/** Tooltip for the display_errors row. */
export function displayErrorsHint(): string {
  return t("php.settings.displayErrorsHint");
}

/** The shared display_errors choices: blank leaves PHP's own default. */
export function displayErrorsSharedOptions(): { value: string; label: string }[] {
  return [
    { value: "", label: t("php.settings.default") },
    { value: "On", label: t("common.on") },
    { value: "Off", label: t("common.off") },
  ];
}

/** The short FFI row label in the settings grid. */
export function ffiShortLabel(): string {
  return t("php.settings.ffiShortLabel");
}

/** The allowlisted setting that allows FFI in web requests (FPM only). */
export const FFI_KEY = "ffi.enable";

/** The FFI switch's accessible name. */
export function ffiLabel(): string {
  return t("php.settings.ffiLabel");
}

/** Tooltip for the FFI row. */
export function ffiHint(): string {
  return t("php.settings.ffiHint");
}

/** Shown when FFI is on but libvips is missing. */
export function libvipsHint(): string {
  return t("php.settings.libvipsHint");
}

/** Shown when no installed version has the FFI extension. */
export function noFfiVersionsHint(): string {
  return t("php.settings.noFfiVersionsHint");
}

/** One Xdebug mode with its labels for the panel. */
export interface XdebugModeOption {
  value: XdebugMode;
  label: string;
  /** The mode chip's label, where it is shorter than `label`. */
  short?: string;
  note?: string;
}

/** Xdebug modes in the daemon's normalised order, with labels for the panel. */
export const XDEBUG_MODES: readonly XdebugModeOption[] = [
  {
    value: "debug",
    get label() {
      return t("php.xdebug.modes.debug");
    },
  },
  {
    value: "develop",
    get label() {
      return t("php.xdebug.modes.develop");
    },
  },
  {
    value: "coverage",
    get label() {
      return t("php.xdebug.modes.coverage");
    },
  },
  {
    value: "profile",
    get label() {
      return t("php.xdebug.modes.profile");
    },
    get note() {
      return t("php.xdebug.slowsEveryRequest");
    },
  },
  {
    value: "trace",
    get label() {
      return t("php.xdebug.modes.trace");
    },
    get short() {
      return t("php.xdebug.modes.traceShort");
    },
    get note() {
      return t("php.xdebug.slowsEveryRequest");
    },
  },
  {
    value: "gcstats",
    get label() {
      return t("php.xdebug.modes.gcstats");
    },
    get short() {
      return t("php.xdebug.modes.gcstatsShort");
    },
  },
];

/** When Xdebug starts a session, with labels for the panel. */
export const XDEBUG_START_OPTIONS: readonly { value: XdebugStart; label: string }[] = [
  {
    value: "always",
    get label() {
      return t("php.xdebug.startAlways");
    },
  },
  {
    value: "trigger",
    get label() {
      return t("php.xdebug.startTrigger");
    },
  },
];

/** Built-in settings a version runs with when it has no `xdebug` entry. */
export const XDEBUG_DEFAULT: XdebugSettings = {
  enabled: false,
  modes: ["debug"],
  start: "always",
};

/** Tooltip on the Xdebug port note. */
export function xdebugIdeHint(): string {
  return t("php.xdebug.ideHint");
}

/** Shown above the custom directives while this version's managed Xdebug is on. */
export function xdebugDirectivesHint(): string {
  return t("php.xdebug.directivesHint");
}

export const XDEBUG_DOCS_URL = "https://yerd.app/guide/xdebug";

/** Shown when no Xdebug build exists for a version. */
export function xdebugUnavailableHint(): string {
  return t("php.xdebug.unavailableHint");
}

/** Every allowlisted setting name, including the select-backed display_errors and ffi.enable. */
export const SETTING_KEYS: readonly string[] = [
  ...TEXT_SETTINGS.map((s) => s.key),
  "display_errors",
  FFI_KEY,
];

/**
 * The value a version effectively runs with for `key`: its override when set,
 * else the global default, else `undefined` (PHP's built-in default).
 */
export function effectiveValue(
  global: Record<string, string>,
  overrides: Record<string, string>,
  key: string,
): string | undefined {
  const o = overrides[key];
  if (o !== undefined && o !== "") return o;
  const g = global[key];
  return g !== undefined && g !== "" ? g : undefined;
}

/** How many allowlisted settings a version's override map actually overrides. */
export function overrideCount(overrides: Record<string, string>): number {
  return SETTING_KEYS.filter((k) => (overrides[k] ?? "") !== "").length;
}

/**
 * Directive names Yerd manages elsewhere, with a hint pointing at that path.
 *
 * A `Map` rather than an object literal so a directive named after something on
 * `Object.prototype` (`constructor`, `toString`, …) can't resolve up the
 * prototype chain and return a function where a hint string is expected.
 */
const RESERVED_DIRECTIVES = new Map<string, () => string>([
  ["extension", () => t("php.directives.useExtensionsCard")],
  ["zend_extension", () => t("php.directives.useExtensionsCard")],
  ["openssl.cafile", () => t("php.directives.caBundle")],
  ["curl.cainfo", () => t("php.directives.caBundle")],
]);

/**
 * Client-side hint for an invalid or reserved custom-directive name; `null`
 * when it looks fine. Mirrors the daemon's `yerd-core` rules loosely - the
 * daemon remains the authority.
 */
export function directiveNameProblem(name: string): string | null {
  if (name === "") return t("php.directives.enterName");
  if (name === FFI_KEY) return t("php.directives.useFfiSetting");
  if (SETTING_KEYS.includes(name)) {
    return t("php.directives.ownRow");
  }
  const reserved = RESERVED_DIRECTIVES.get(name);
  if (reserved) return reserved();
  if (name.startsWith("pm.")) {
    return t("php.directives.poolSettings");
  }
  if (!/^[A-Za-z_][A-Za-z0-9._-]*$/.test(name) || name.length > 128) {
    return t("php.directives.badName");
  }
  return null;
}

/**
 * Client-side hint for an invalid custom-directive value; `null` when it looks
 * fine. Rejects the ini/FPM metacharacters and control characters the daemon
 * refuses.
 */
export function directiveValueProblem(value: string): string | null {
  if (value.trim() === "") return t("php.directives.enterValue");
  if (value.length > 256) return t("php.directives.tooLong");
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u001f\u007f[\]=;#]/.test(value)) {
    return t("php.directives.badValue");
  }
  return null;
}

/**
 * Client-side hint for an invalid FPM `max_children` value; `null` when it
 * looks fine. An empty field is valid and means "reset to the default", so it
 * returns `null` too. Mirrors `yerd-core`'s `1..=1024` bound - the daemon
 * remains the authority.
 */
export function poolMaxChildrenProblem(value: string): string | null {
  const trimmed = value.trim();
  if (trimmed === "") return null;
  if (!/^\d+$/.test(trimmed)) return t("php.directives.wholeNumber");
  const n = Number(trimmed);
  if (n < 1 || n > 1024) return t("php.directives.poolRange");
  return null;
}

/** The version-only FPM worker ceiling, shown as a settings-grid row. */
export const POOL_MAX_CHILDREN_KEY = "max_children";

/** The worker ceiling a version runs with when it has no override. */
export const POOL_DEFAULT = "16";

/** Tooltip for the FPM workers row. */
export function poolHint(): string {
  return t("php.settings.poolHint");
}

/**
 * The settings grid's row order, as drawn: the shared allowlist first, then the
 * version-only rows (the worker ceiling and FFI). Callers drop the rows a pane
 * doesn't show.
 */
export const GRID_ORDER: readonly string[] = [
  "memory_limit",
  "upload_max_filesize",
  "post_max_size",
  "max_execution_time",
  "max_file_uploads",
  "max_input_time",
  "display_errors",
  "error_reporting",
  POOL_MAX_CHILDREN_KEY,
  FFI_KEY,
];

/**
 * How many of a version's grid rows are changed from the shared defaults: every
 * non-empty allowlisted value plus a non-empty worker ceiling. An FFI override
 * is ignored when the build lacks FFI, since its row is hidden.
 */
export function changedCount(
  form: Record<string, string>,
  poolValue: string,
  ffiAvailable: boolean,
): number {
  const settings = SETTING_KEYS.filter(
    (k) => (ffiAvailable || k !== FFI_KEY) && (form[k] ?? "").trim() !== "",
  ).length;
  return settings + (poolValue.trim() !== "" ? 1 : 0);
}

/**
 * A version's display_errors choices: On and Off when the shared defaults set a
 * value (picking it again means inherit), else Default, On and Off.
 */
export function displayErrorsOptions(
  inherited: string | undefined,
): { value: string; label: string }[] {
  const all = displayErrorsSharedOptions();
  return inherited ? all.slice(1) : all;
}

/** The override to stage for a picked display_errors value: blank when it matches the inherited one. */
export function displayErrorsPick(picked: string, inherited: string | undefined): string {
  return inherited !== undefined && picked === inherited ? "" : picked;
}
