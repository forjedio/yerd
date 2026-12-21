<script setup lang="ts">
import {
  ArrowRight,
  CircleAlert,
  Download,
  Lock,
  Plug,
  RefreshCw,
  RotateCw,
  Trash2,
  TriangleAlert,
} from "lucide-vue-next";
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { RouterLink } from "vue-router";

import AboutSection from "@/components/AboutSection.vue";
import NetworkProxyCard from "@/components/NetworkProxyCard.vue";
import PageHeader from "@/components/PageHeader.vue";
import SiteProcessDefaultsCard from "@/components/SiteProcessDefaultsCard.vue";
import ConnectAgentDialog from "@/components/settings/ConnectAgentDialog.vue";
import DiagnosticsDialog from "@/components/settings/DiagnosticsDialog.vue";
import GuiLogsDialog from "@/components/settings/GuiLogsDialog.vue";
import MadeByForjed from "@/components/settings/MadeByForjed.vue";
import SettingRow from "@/components/settings/SettingRow.vue";
import SettingsGroup from "@/components/settings/SettingsGroup.vue";
import TldCard from "@/components/settings/TldCard.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Input from "@/components/ui/Input.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Select from "@/components/ui/Select.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { useDaemon } from "@/composables/useDaemon";
import { MIN_PORT, MAX_PORT, useFallbackPorts } from "@/composables/useFallbackPorts";
import { loadIdes, rescanIdes, useIdes } from "@/composables/useIdes";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import { useAboutRequests, useUpdateCheck } from "@/composables/useUpdateCheck";
import { useWideLayout } from "@/composables/useWideLayout";
import { LANGUAGE_OPTIONS, parseLanguage, setLocale } from "@/i18n";
import {
  cliPathStatus,
  daemonInfo,
  dumpsStatus,
  getAppLifecycle,
  getAutostart,
  getPreferredIde,
  getTrayIconVariant,
  installCliToPath,
  IpcError,
  openLoginItems,
  removeCliFromPath,
  setAutostartDaemon,
  setAutostartGui,
  setAutostartGuiMinimized,
  setLanguage,
  setMcpEnabled,
  setPreferredIde,
  setStartDaemonWithApp,
  setStopDaemonOnQuit,
  setSymlinkProtection,
  setTrayIconVariant,
} from "@/ipc/client";
import type {
  AppLifecycle,
  AutostartState,
  CliPathStatus,
  Language,
  TitleBarStyle,
  TrayIconVariant,
} from "@/ipc/types";
import { systemLabel } from "@/lib/ideChoice";
import { portFromAddr, settingsBanners } from "@/lib/settings";
import { useTheme } from "@/lib/theme";
import { useTitleBarStyle } from "@/lib/titleBarStyle";
import { toastOnError } from "@/lib/toastActions";

const { connected, report, refresh: refreshStatus } = useDaemon();
const tld = useTld();
const toast = useToast();
const { t, locale } = useI18n();
const updates = useUpdateCheck();
useAboutRequests(() => void updates.refreshCached());
const { pref, setTheme } = useTheme();
const { style: titleBarStyle, setTitleBarStyle } = useTitleBarStyle();

const busy = ref<string | null>(null);
const autostart = ref<AutostartState | null>(null);
const lifecycle = ref<AppLifecycle | null>(null);
// Host platform - drives macOS-specific daemon copy (on macOS the daemon runs
// as a background login item registered via SMAppService; see below) and
// whether the Terminal CLI and Preferred editor rows are shown.
const { isMac, supportsPathInstall } = usePlatform();
const { installedIdes } = useIdes();
const cli = ref<CliPathStatus | null>(null);

const themeOptions = computed(() => [
  { value: "system" as const, label: t("settings.general.theme.system") },
  { value: "light" as const, label: t("settings.general.theme.light") },
  { value: "dark" as const, label: t("settings.general.theme.dark") },
]);

const trayIconVariant = ref<TrayIconVariant>("auto");
const trayIconOptions = computed(() => [
  { value: "auto" as const, label: t("settings.general.automatic") },
  { value: "light-y" as const, label: t("settings.general.tray.lightY") },
  { value: "dark-y" as const, label: t("settings.general.tray.darkY") },
  { value: "full" as const, label: t("settings.general.tray.full") },
]);

const titleBarStyleOptions = computed(() => [
  { value: "auto" as const, label: t("settings.general.automatic") },
  { value: "macos" as const, label: "macOS" },
  { value: "linux" as const, label: "Linux" },
  { value: "windows" as const, label: "Windows" },
]);

const languageBusy = ref(false);
const selectedLanguage = computed(() => parseLanguage(locale.value));

/** Persist the language in the daemon, then switch this window at once (the
 *  bridge also tells the other windows, the tray and the CLI follows the
 *  config). */
async function setLanguagePref(next: Language): Promise<void> {
  languageBusy.value = true;
  try {
    await setLanguage(next);
    setLocale(next);
    toast.success(t("settings.language.changed"));
  } catch (e) {
    toast.error(t("settings.language.failed"), (e as IpcError).message);
  } finally {
    languageBusy.value = false;
  }
}

async function setTitleBarStylePref(next: TitleBarStyle): Promise<void> {
  try {
    await setTitleBarStyle(next);
  } catch (e) {
    toast.error(t("settings.general.errors.titleBar"), (e as IpcError).message);
  }
}

const running = computed(() => connected.value === true);
const wide = useWideLayout();

const banners = computed(() =>
  settingsBanners(autostart.value, running.value ? report.value : null),
);

const connectAgentOpen = ref(false);
const logsOpen = ref(false);
const diagnosticsOpen = ref(false);

function onThemeChange(value: string): void {
  if (value === "system" || value === "light" || value === "dark") setTheme(value);
}

// ── data loads ──
async function loadAutostart(): Promise<void> {
  try {
    autostart.value = await getAutostart();
  } catch (e) {
    toast.error(t("settings.general.errors.loadStartup"), (e as IpcError).message);
  }
}

async function loadLifecycle(): Promise<void> {
  try {
    lifecycle.value = await getAppLifecycle();
  } catch (e) {
    toast.error(t("settings.general.errors.loadStartup"), (e as IpcError).message);
  }
}

async function loadTrayIconVariant(): Promise<void> {
  try {
    trayIconVariant.value = await getTrayIconVariant();
  } catch (e) {
    toast.error(t("settings.general.errors.loadTray"), (e as IpcError).message);
  }
}

async function setTrayIconVariantPref(variant: TrayIconVariant): Promise<void> {
  const previous = trayIconVariant.value;
  trayIconVariant.value = variant;
  try {
    await setTrayIconVariant(variant);
  } catch (e) {
    trayIconVariant.value = previous;
    toast.error(t("settings.general.errors.tray"), (e as IpcError).message);
  }
}

// ── preferred editor ──
// The stored preference: "auto", "system", or an editor id. Kept raw so an id
// this host can't see (uninstalled, or set on another machine) survives untouched.
const preferredIde = ref("auto");

const preferredIdeOptions = computed(() => [
  { value: "auto", label: t("settings.general.editor.autoDetect") },
  ...installedIdes.value.map((ide) => ({ value: ide.id, label: ide.label })),
  { value: "system", label: systemLabel() },
]);

// A native <select> renders blank when its value matches no option, so an
// unresolvable stored id shows as Auto-detect without rewriting the preference.
const preferredIdeSelection = computed(() =>
  preferredIdeOptions.value.some((o) => o.value === preferredIde.value)
    ? preferredIde.value
    : "auto",
);

async function loadPreferredIde(): Promise<void> {
  try {
    preferredIde.value = (await getPreferredIde()) ?? "auto";
  } catch (e) {
    toast.error(t("settings.general.errors.loadEditor"), (e as IpcError).message);
  }
}

async function setPreferredIdePref(next: string): Promise<void> {
  const previous = preferredIde.value;
  preferredIde.value = next;
  try {
    await setPreferredIde(next === "auto" ? null : next);
  } catch (e) {
    preferredIde.value = previous;
    toast.error(t("settings.general.errors.editor"), (e as IpcError).message);
  }
}

/** A rescan usually changes nothing visible (the picker already lists what was
 *  found), so it confirms itself with a count. Kept brief: it's an idempotent
 *  action the user may click a few times while installing an editor, and a
 *  stack of identical toasts would be worse than none. */
const RESCAN_TOAST_MS = 1500;

async function rescanEditors(): Promise<void> {
  busy.value = "ide:rescan";
  try {
    const found = await rescanIdes();
    toast.success(
      found === 0 ? t("settings.general.editor.noneFound") : t("settings.general.editor.found", found),
      undefined,
      RESCAN_TOAST_MS,
    );
  } catch (e) {
    toast.error(t("settings.general.errors.detectEditors"), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

// ── CLI on PATH (macOS + Linux) + Login-Items approval ──
async function loadCli(): Promise<void> {
  try {
    cli.value = await cliPathStatus();
  } catch {
    cli.value = null;
  }
}

async function toggleCliPath(): Promise<void> {
  busy.value = "cli:path";
  try {
    if (cli.value?.installed) {
      await removeCliFromPath();
    } else {
      await installCliToPath();
    }
  } catch (e) {
    toast.error(t("settings.general.errors.cliPath"), (e as IpcError).message);
  } finally {
    busy.value = null;
    await loadCli();
  }
}

async function openApproval(): Promise<void> {
  await toastOnError(t("settings.general.errors.loginItems"), () => openLoginItems());
}

onMounted(() => {
  loadAutostart();
  void loadLifecycle();
  void loadPlatform();
  loadCli();
  void loadTrayIconVariant();
  void loadIdes();
  void loadPreferredIde();
  if (running.value) {
    void loadApplicationPorts();
  }
});

// Reload the editable port values whenever the daemon comes up.
watch(running, (up) => {
  if (up) void loadApplicationPorts();
});

// ── application ports (HTTP/HTTPS fallback, DNS, mail, dumps) ──
const { applyAndRestart, validate: validateFallbackPorts, validateLoopback } =
  useFallbackPorts();
const fbHttp = ref("");
const fbHttps = ref("");
const dnsPort = ref("");
const mailPort = ref("");
const dumpsPort = ref("");
// The values last loaded from / saved to the daemon, to detect a real change.
const fbHttpSaved = ref("");
const fbHttpsSaved = ref("");
const dnsPortSaved = ref("");
const mailPortSaved = ref("");
const dumpsPortSaved = ref("");
const applicationPortsOpen = ref(false);

/** The five port inputs in drawn order; `web` marks the HTTP/HTTPS pair. */
const portFields = computed(() => [
  {
    id: "ap-http",
    label: "HTTP",
    model: fbHttp,
    aria: t("settings.general.ports.httpAria"),
    placeholder: "8080",
    web: true,
  },
  {
    id: "ap-https",
    label: "HTTPS",
    model: fbHttps,
    aria: t("settings.general.ports.httpsAria"),
    placeholder: "8443",
    web: true,
  },
  {
    id: "ap-dns",
    label: "DNS",
    model: dnsPort,
    aria: t("settings.general.ports.dnsAria"),
    placeholder: "1053",
    web: false,
  },
  {
    id: "ap-mail",
    label: t("settings.general.ports.mail"),
    model: mailPort,
    aria: t("settings.general.ports.mailAria"),
    placeholder: "2525",
    web: false,
  },
  {
    id: "ap-dumps",
    label: t("settings.general.ports.dumps"),
    model: dumpsPort,
    aria: t("settings.general.ports.dumpsAria"),
    placeholder: "2304",
    web: false,
  },
]);

/**
 * Loads the five ports and snapshots them as saved. HTTP/HTTPS and DNS come from
 * `daemonInfo`, dumps from its own status call, mail from the live report. DNS
 * prefers the configured `dns_port` and falls back to the bound address (always
 * present, even on an older daemon that omits `dns_port`). A failed fetch clears
 * its fields so stale ports can't be shown or re-saved.
 */
async function loadApplicationPorts(): Promise<void> {
  try {
    const info = await daemonInfo();
    fbHttp.value = info.fallback_http ? String(info.fallback_http) : "";
    fbHttps.value = info.fallback_https ? String(info.fallback_https) : "";
    const dp = info.dns_port || portFromAddr(report.value?.dns_addr);
    dnsPort.value = dp ? String(dp) : "";
  } catch {
    fbHttp.value = "";
    fbHttps.value = "";
    dnsPort.value = "";
  }
  try {
    const d = await dumpsStatus();
    dumpsPort.value = d.port ? String(d.port) : "";
  } catch {
    dumpsPort.value = "";
  }
  const mp = report.value?.mail?.port;
  mailPort.value = mp ? String(mp) : "";
  fbHttpSaved.value = fbHttp.value;
  fbHttpsSaved.value = fbHttps.value;
  dnsPortSaved.value = dnsPort.value;
  mailPortSaved.value = mailPort.value;
  dumpsPortSaved.value = dumpsPort.value;
}

// The mail port lives in the status report, which can lag the first paint by one
// poll. Fill it once it arrives, but only while the field is still untouched.
watch(
  () => report.value?.mail?.port,
  (p) => {
    if (p != null && mailPort.value === "" && mailPortSaved.value === "") {
      mailPort.value = String(p);
      mailPortSaved.value = String(p);
    }
  },
);

// Same for DNS against an older daemon that omits `dns_port` from `daemonInfo`:
// backfill from the bound `dns_addr` once the report arrives, while untouched.
watch(
  () => report.value?.dns_addr,
  (addr) => {
    const p = portFromAddr(addr);
    if (p && dnsPort.value === "" && dnsPortSaved.value === "") {
      dnsPort.value = String(p);
      dnsPortSaved.value = String(p);
    }
  },
);

// macOS port forwarder is pinned to the current HTTP/HTTPS ports, so lock those
// inputs until the user un-elevates (Doctor). Only fires on macOS (Linux reports null).
// DNS/mail/dumps are unaffected and stay editable.
const portsElevated = computed(() => report.value?.port_redirect === true);
const webPortsChanged = computed(
  () => fbHttp.value !== fbHttpSaved.value || fbHttps.value !== fbHttpsSaved.value,
);
/** While elevated the web ports are pinned and never submitted, so a stale web
 *  delta must not turn Save on (or get snapshotted as if applied). */
const applicationPortsChanged = computed(
  () =>
    (!portsElevated.value && webPortsChanged.value) ||
    dnsPort.value !== dnsPortSaved.value ||
    mailPort.value !== mailPortSaved.value ||
    dumpsPort.value !== dumpsPortSaved.value,
);

/** Pre-validates only the fields that changed (and are editable), so the
 *  confirm dialog never opens on input the daemon would reject anyway. */
function openApplicationPorts(): void {
  if (!portsElevated.value && webPortsChanged.value) {
    const err = validateFallbackPorts(Number(fbHttp.value), Number(fbHttps.value));
    if (err) {
      toast.error(t("settings.general.ports.invalid"), err);
      return;
    }
  }
  for (const [label, ref_, saved] of [
    ["DNS", dnsPort, dnsPortSaved],
    [t("fallbackPorts.labelMail"), mailPort, mailPortSaved],
    [t("fallbackPorts.labelDumps"), dumpsPort, dumpsPortSaved],
  ] as const) {
    if (ref_.value !== saved.value) {
      const err = validateLoopback(label, Number(ref_.value));
      if (err) {
        toast.error(t("settings.general.ports.invalid"), err);
        return;
      }
    }
  }
  void nextTick(() => {
    applicationPortsOpen.value = true;
  });
}

/**
 * Applies the changed ports and restarts the daemon. HTTP/HTTPS are omitted
 * while elevated (the redirect pins them) or unchanged, and are re-snapshotted
 * only when submitted so a pinned edit isn't recorded as applied. On failure
 * the user's edits stay in place to adjust and retry.
 */
async function confirmApplicationPorts(): Promise<void> {
  applicationPortsOpen.value = false;
  busy.value = "application-ports";
  try {
    const changes: Parameters<typeof applyAndRestart>[0] = {};
    if (!portsElevated.value && webPortsChanged.value) {
      changes.web = { http: Number(fbHttp.value), https: Number(fbHttps.value) };
    }
    if (dnsPort.value !== dnsPortSaved.value) changes.dns = Number(dnsPort.value);
    if (mailPort.value !== mailPortSaved.value) changes.mail = Number(mailPort.value);
    if (dumpsPort.value !== dumpsPortSaved.value) changes.dumps = Number(dumpsPort.value);

    const res = await applyAndRestart(changes);
    if (res.ok) {
      if (changes.web) {
        fbHttpSaved.value = fbHttp.value;
        fbHttpsSaved.value = fbHttps.value;
      }
      dnsPortSaved.value = dnsPort.value;
      mailPortSaved.value = mailPort.value;
      dumpsPortSaved.value = dumpsPort.value;
      toast.success(t("settings.general.ports.updated"), t("settings.general.ports.updatedBody"));
    } else {
      toast.error(
        t("settings.general.ports.failed"),
        res.message ?? t("settings.general.ports.stillDegraded"),
      );
    }
  } finally {
    busy.value = null;
    await refreshStatus();
  }
}

// ── symlink protection (global proxy setting, from the status report) ──
// Default to protected (true) when the report hasn't arrived or predates the field.
const symlinkProtection = ref(true);
watch(
  () => report.value?.symlink_protection,
  (v) => {
    if (v !== undefined) symlinkProtection.value = v;
  },
  { immediate: true },
);

// ── MCP server (AI agents) ────────────────────────────────────────────────
// Opt-in, so default to off when the report hasn't arrived or predates the field.
const mcpEnabled = ref(false);
watch(
  () => report.value?.mcp_enabled,
  (v) => {
    if (v !== undefined) mcpEnabled.value = v;
  },
  { immediate: true },
);

// `yerd` reaches the shell PATH via the Terminal CLI shim on macOS; a packaged
// Linux install already puts it there, so only macOS gates on `cli.installed`.
const mcpNeedsCliPath = computed(() => isMac.value && !cli.value?.installed);

async function toggleMcp(on: boolean): Promise<void> {
  busy.value = "mcp";
  try {
    await setMcpEnabled(on);
    mcpEnabled.value = on;
    if (on) {
      toast.success(t("settings.general.mcp.enabled"), t("settings.general.mcp.enabledBody"));
    } else {
      toast.info(t("settings.general.mcp.disabled"), t("settings.general.mcp.disabledBody"));
    }
    await refreshStatus();
  } catch (e) {
    toast.error(t("settings.general.errors.mcp"), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

const symlinkProtectionOffOpen = ref(false);

// Enabling protection is safe and applies immediately; disabling it lowers a
// security boundary for every site, so route that direction through a confirm.
function onSymlinkProtectionToggle(on: boolean): void {
  if (on) {
    void toggleSymlinkProtection(true);
    return;
  }
  void nextTick(() => {
    symlinkProtectionOffOpen.value = true;
  });
}

async function toggleSymlinkProtection(on: boolean): Promise<void> {
  busy.value = "symlink-protection";
  try {
    await setSymlinkProtection(on);
    symlinkProtection.value = on;
    if (on) {
      toast.success(
        t("settings.general.symlink.enabled"),
        t("settings.general.symlink.enabledBody"),
      );
    } else {
      toast.info(
        t("settings.general.symlink.disabled"),
        t("settings.general.symlink.disabledBody"),
      );
    }
    await refreshStatus();
  } catch (e) {
    toast.error(t("settings.general.errors.symlink"), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

async function confirmDisableSymlinkProtection(): Promise<void> {
  symlinkProtectionOffOpen.value = false;
  await toggleSymlinkProtection(false);
}

// ── autostart toggles ──
async function toggleDaemonLogin(on: boolean): Promise<void> {
  busy.value = "login:daemon";
  try {
    await setAutostartDaemon(on);
  } catch (e) {
    toast.error(t("settings.general.errors.daemonAutostart"), (e as IpcError).message);
  } finally {
    busy.value = null;
    await loadAutostart();
  }
}

async function toggleGuiLogin(on: boolean): Promise<void> {
  busy.value = "login:gui";
  try {
    await setAutostartGui(on);
  } catch (e) {
    toast.error(t("settings.general.errors.guiAutostart"), (e as IpcError).message);
  } finally {
    busy.value = null;
    await loadAutostart();
  }
}

async function toggleGuiMinimized(on: boolean): Promise<void> {
  busy.value = "login:gui-min";
  try {
    await setAutostartGuiMinimized(on);
  } catch (e) {
    toast.error(t("settings.general.errors.minimized"), (e as IpcError).message);
  } finally {
    busy.value = null;
    await loadAutostart();
  }
}

async function toggleStartWithApp(on: boolean): Promise<void> {
  busy.value = "app:daemon-start";
  try {
    await setStartDaemonWithApp(on);
  } catch (e) {
    toast.error(t("settings.general.errors.daemonWithApp"), (e as IpcError).message);
  } finally {
    busy.value = null;
    await loadLifecycle();
  }
}

async function toggleStopOnQuit(on: boolean): Promise<void> {
  busy.value = "app:daemon-stop";
  try {
    await setStopDaemonOnQuit(on);
  } catch (e) {
    toast.error(t("settings.general.errors.daemonStopOnQuit"), (e as IpcError).message);
  } finally {
    busy.value = null;
    await loadLifecycle();
  }
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <PageHeader :title="$t('nav.settings')" />

    <div class="flex min-h-0 flex-1" :data-layout="wide ? 'wide' : 'compact'">
      <div
        :class="[
          'min-w-0 flex-1 space-y-5 overflow-y-auto pb-8',
          wide ? 'px-7 pt-6' : 'px-6 pt-5',
        ]"
      >
        <AboutSection
          v-if="!wide"
          layout="card"
          :updates="updates"
          @logs="logsOpen = true"
          @diagnostics="diagnosticsOpen = true"
        />

        <div
          v-for="b in banners"
          :key="b.id"
          :class="[
            'flex gap-3 rounded-[10px] border p-4',
            b.tone === 'warning'
              ? 'border-warning/40 bg-warning/10'
              : 'border-destructive/40 bg-destructive/10',
          ]"
          :data-testid="`banner-${b.id}`"
        >
          <TriangleAlert v-if="b.tone === 'warning'" class="mt-0.5 size-4 shrink-0 text-warning" />
          <CircleAlert v-else class="mt-0.5 size-4 shrink-0 text-destructive" />
          <div class="min-w-0">
            <p class="text-[13.5px] font-semibold">{{ b.title }}</p>
            <p class="mt-0.5 text-[12.5px] text-muted-foreground">{{ b.body }}</p>
            <Button
              v-if="b.loginItems"
              variant="outline"
              size="sm"
              class="mt-3"
              @click="openApproval"
            >
              {{ $t("settings.general.openLoginItems") }}
            </Button>
          </div>
        </div>

        <SettingsGroup :label="$t('settings.general.startup.group')">
          <SettingRow :label="$t('settings.general.startup.daemon')">
            <template #description>
              {{ autostart?.daemonSystemManaged
                ? $t("settings.general.startup.daemonSystem")
                : autostart?.daemonSupported === false
                ? $t("settings.general.startup.daemonUnsupported")
                : isMac
                  ? $t("settings.general.startup.daemonMac", { tld })
                  : $t("settings.general.startup.daemonLinux", { tld }) }}
            </template>
            <template #control>
              <Switch
                v-if="!autostart?.daemonSystemManaged"
                :model-value="autostart?.daemon ?? false"
                :disabled="busy === 'login:daemon' || autostart?.daemonSupported === false"
                :aria-label="$t('settings.general.startup.daemonAria')"
                @update:model-value="toggleDaemonLogin"
              />
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.startup.gui')">
            <template #description>{{ $t("settings.general.startup.guiDescription") }}</template>
            <template #control>
              <Switch
                :model-value="autostart?.gui ?? false"
                :disabled="busy === 'login:gui'"
                :aria-label="$t('settings.general.startup.guiAria')"
                @update:model-value="toggleGuiLogin"
              />
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.startup.minimized')">
            <template #description>{{ $t("settings.general.startup.minimizedDescription") }}</template>
            <template #control>
              <Switch
                :model-value="autostart?.guiMinimized ?? false"
                :disabled="busy === 'login:gui-min' || !autostart?.gui"
                :aria-label="$t('settings.general.startup.minimizedAria')"
                @update:model-value="toggleGuiMinimized"
              />
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.startup.daemonWithApp')">
            <template #description>{{ $t("settings.general.startup.daemonWithAppDescription") }}</template>
            <template #control>
              <Switch
                :model-value="lifecycle?.startDaemonWithApp ?? true"
                :disabled="busy === 'app:daemon-start'"
                :aria-label="$t('settings.general.startup.daemonWithAppAria')"
                @update:model-value="toggleStartWithApp"
              />
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.startup.daemonStopOnQuit')">
            <template #description>{{ $t("settings.general.startup.daemonStopOnQuitDescription") }}</template>
            <template #control>
              <Switch
                :model-value="lifecycle?.stopDaemonOnQuit ?? false"
                :disabled="busy === 'app:daemon-stop'"
                :aria-label="$t('settings.general.startup.daemonStopOnQuitAria')"
                @update:model-value="toggleStopOnQuit"
              />
            </template>
          </SettingRow>
        </SettingsGroup>

        <SettingsGroup :label="$t('settings.general.appearance')">
          <SettingRow :label="$t('settings.language.label')">
            <template #description>{{ $t("settings.language.description") }}</template>
            <template #control>
              <span :title="running ? undefined : $t('common.daemonNotRunning')">
                <Select
                  :model-value="selectedLanguage"
                  :options="LANGUAGE_OPTIONS"
                  :disabled="!running || languageBusy"
                  :aria-label="$t('settings.language.label')"
                  class="h-[34px] w-[200px]"
                  @update:model-value="setLanguagePref"
                />
              </span>
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.theme.label')">
            <template #description>{{ $t("settings.general.theme.description") }}</template>
            <template #control>
              <SegmentedControl
                :model-value="pref"
                :options="themeOptions"
                size="md"
                variant="plain"
                :aria-label="$t('settings.general.theme.label')"
                @update:model-value="onThemeChange"
              />
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.tray.label')">
            <template #description>
              {{ isMac ? $t("settings.general.tray.descriptionMac") : $t("settings.general.tray.description") }}
            </template>
            <template #control>
              <Select
                :model-value="trayIconVariant"
                :options="trayIconOptions"
                :aria-label="$t('settings.general.tray.label')"
                class="h-[34px] w-[200px]"
                @update:model-value="setTrayIconVariantPref"
              />
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.titleBar.label')">
            <template #description>{{ $t("settings.general.titleBar.description") }}</template>
            <template #control>
              <Select
                :model-value="titleBarStyle"
                :options="titleBarStyleOptions"
                :aria-label="$t('settings.general.titleBar.label')"
                class="h-[34px] w-[200px]"
                @update:model-value="setTitleBarStylePref"
              />
            </template>
          </SettingRow>
          <!-- Same macOS-or-Linux predicate as the PATH install: host editor
               launching has no Windows adapter either. -->
          <SettingRow v-if="supportsPathInstall" :label="$t('settings.general.editor.label')">
            <template #description>{{ $t("settings.general.editor.description") }}</template>
            <template #control>
              <Select
                :model-value="preferredIdeSelection"
                :options="preferredIdeOptions"
                :aria-label="$t('settings.general.editor.label')"
                class="h-[34px] w-[200px]"
                @update:model-value="setPreferredIdePref"
              />
              <Button
                variant="outline"
                size="sm"
                class="h-[34px]"
                :disabled="busy === 'ide:rescan'"
                :title="$t('settings.general.editor.rescanTitle')"
                @click="rescanEditors"
              >
                <Spinner v-if="busy === 'ide:rescan'" class="size-4" />
                <RefreshCw v-else />
                {{ $t("settings.general.editor.rescan") }}
              </Button>
            </template>
          </SettingRow>
        </SettingsGroup>

        <SettingsGroup v-if="running" :label="$t('settings.general.ports.group')">
          <div class="grid grid-cols-5 gap-3 px-[18px] pb-4 pt-4">
            <div
              v-for="field in portFields"
              :key="field.id"
              class="min-w-0 space-y-1.5"
            >
              <label :for="field.id" class="block truncate text-[12.5px] text-muted-foreground">
                {{ field.label }}
              </label>
              <div :class="['relative rounded-md', field.web && portsElevated && 'bg-sidebar']">
                <Lock
                  v-if="field.web && portsElevated"
                  class="pointer-events-none absolute left-2.5 top-1/2 size-3.5 -translate-y-1/2 text-faint"
                  aria-hidden="true"
                />
                <Input
                  :id="field.id"
                  v-model="field.model.value"
                  type="number"
                  inputmode="numeric"
                  :min="field.web ? MIN_PORT : 1"
                  :max="MAX_PORT"
                  :disabled="
                    field.web
                      ? portsElevated || busy === 'application-ports'
                      : busy === 'application-ports'
                  "
                  :aria-label="field.aria"
                  :placeholder="field.placeholder"
                  :class="[
                    'h-[34px] font-mono',
                    field.web && portsElevated && 'pl-8 text-faint disabled:opacity-100',
                  ]"
                />
              </div>
            </div>
          </div>
          <div class="flex flex-wrap items-center gap-3 px-[18px] py-2.5">
            <p
              v-if="portsElevated"
              class="flex min-w-0 items-center gap-2 text-[12.5px] text-muted-foreground"
              data-testid="ports-elevated"
            >
              <Lock class="size-3.5 shrink-0 text-brand" aria-hidden="true" />
              {{ $t("settings.general.ports.pinned") }}
              <RouterLink
                to="/doctor"
                class="inline-flex items-center gap-1 font-medium text-brand hover:underline"
              >
                {{ $t("settings.general.ports.openDoctor") }} <ArrowRight class="size-3.5" />
              </RouterLink>
            </p>
            <p v-else class="min-w-0 text-[12.5px] text-faint">
              {{ $t("settings.general.ports.hint", { min: MIN_PORT }) }}
            </p>
            <Button
              size="sm"
              class="ml-auto"
              :disabled="!applicationPortsChanged || busy === 'application-ports'"
              @click="openApplicationPorts"
            >
              <Spinner v-if="busy === 'application-ports'" class="size-4" />
              <RotateCw v-else />
              {{ $t("settings.general.ports.saveRestart") }}
            </Button>
          </div>
        </SettingsGroup>

        <TldCard v-if="running" />

        <SettingsGroup :label="$t('settings.general.integrations')">
          <SettingRow :label="$t('settings.general.mcp.label')" description-id="mcp-enabled-desc">
            <template #description>
              {{ mcpEnabled
                ? $t("settings.general.mcp.descriptionOn")
                : $t("settings.general.mcp.descriptionOff") }}
            </template>
            <template #control>
              <Button
                v-if="mcpEnabled"
                variant="outline"
                size="sm"
                @click="connectAgentOpen = true"
              >
                <Plug /> {{ $t("settings.general.mcp.connect") }}
              </Button>
              <Switch
                :model-value="mcpEnabled"
                :disabled="busy === 'mcp' || !connected"
                :aria-label="$t('settings.general.mcp.aria')"
                aria-describedby="mcp-enabled-desc"
                @update:model-value="toggleMcp"
              />
            </template>
          </SettingRow>
          <!-- `yerd` itself is already on PATH on a packaged Linux install, but
               this also puts the PHP/tool shims dir on PATH, so it's still
               useful there. -->
          <SettingRow v-if="supportsPathInstall" :label="$t('settings.general.cli.label')">
            <template #description>
              {{ cli?.installed
                ? $t("settings.general.cli.installed")
                : $t("settings.general.cli.notInstalled") }}
            </template>
            <template #control>
              <Button
                variant="outline"
                size="sm"
                :disabled="busy === 'cli:path'"
                @click="toggleCliPath"
              >
                <Spinner v-if="busy === 'cli:path'" class="size-4" />
                <Trash2 v-else-if="cli?.installed" />
                <Download v-else />
                {{ cli?.installed ? $t("common.remove") : $t("common.install") }}
              </Button>
            </template>
          </SettingRow>
          <SettingRow :label="$t('settings.general.symlink.label')" description-id="symlink-protection-desc">
            <template #description>
              {{ symlinkProtection
                ? $t("settings.general.symlink.descriptionOn")
                : $t("settings.general.symlink.descriptionOff") }}
            </template>
            <template #control>
              <Switch
                :model-value="symlinkProtection"
                :disabled="busy === 'symlink-protection' || !connected"
                :aria-label="$t('settings.general.symlink.label')"
                aria-describedby="symlink-protection-desc"
                @update:model-value="onSymlinkProtectionToggle"
              />
            </template>
          </SettingRow>
        </SettingsGroup>

        <NetworkProxyCard v-if="running" />

        <SiteProcessDefaultsCard v-if="running" />

        <MadeByForjed v-if="!wide" class="pt-2 text-center" />
      </div>

      <aside
        v-if="wide"
        class="flex w-[302px] shrink-0 flex-col overflow-y-auto border-l bg-sidebar px-6 pb-5 pt-7"
      >
        <AboutSection
          layout="column"
          :updates="updates"
          @logs="logsOpen = true"
          @diagnostics="diagnosticsOpen = true"
        />
        <MadeByForjed class="mt-auto pt-6" />
      </aside>
    </div>

    <ConnectAgentDialog v-model:open="connectAgentOpen" :needs-cli-path="mcpNeedsCliPath" />
    <GuiLogsDialog v-model:open="logsOpen" />
    <DiagnosticsDialog v-model:open="diagnosticsOpen" />

    <DialogFrame
      v-model:open="applicationPortsOpen"
      :title="$t('settings.general.ports.confirmTitle')"
      width="md"
    >
      <p class="text-[13px] text-muted-foreground">
        <i18n-t scope="global" keypath="settings.general.ports.confirmBody" tag="span">
          <template #tld><strong class="text-foreground">.{{ tld }}</strong></template>
        </i18n-t>
      </p>
      <template #footer>
        <Button variant="outline" @click="applicationPortsOpen = false">{{ $t("common.cancel") }}</Button>
        <Button @click="confirmApplicationPorts">
          <RotateCw /> {{ $t("settings.general.ports.saveRestart") }}
        </Button>
      </template>
    </DialogFrame>

    <DialogFrame
      v-model:open="symlinkProtectionOffOpen"
      :title="$t('settings.general.symlink.confirmTitle')"
      width="md"
    >
      <p class="text-[13px] text-muted-foreground">
        <i18n-t scope="global" keypath="settings.general.symlink.confirmBody" tag="span">
          <template #every>
            <strong class="text-foreground">{{ $t("settings.general.symlink.every") }}</strong>
          </template>
        </i18n-t>
      </p>
      <p class="mt-3 text-[13px] text-muted-foreground">
        {{ $t("settings.general.symlink.confirmTunnel") }}
      </p>
      <template #footer>
        <Button variant="outline" @click="symlinkProtectionOffOpen = false">
          {{ $t("common.cancel") }}
        </Button>
        <Button variant="destructive" @click="confirmDisableSymlinkProtection">
          {{ $t("settings.general.symlink.turnOff") }}
        </Button>
      </template>
    </DialogFrame>
  </div>
</template>
