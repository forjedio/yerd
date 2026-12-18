import type { AutostartState, StatusReport, UpdateStatusResponse } from "@/ipc/types";
import { t } from "@/i18n";
import { humaniseAgo } from "@/lib/utils";

/** Pure derivations for the Settings screen and its About section. No I/O. */

/**
 * Whether the app should start the daemon on launch: never when it's already
 * reachable, and otherwise unless the user turned off "start the daemon with
 * the app". `null` (the setting couldn't be read) keeps the old always-start
 * behaviour.
 */
export function shouldAutoStartDaemon(reachable: boolean, startWithApp: boolean | null): boolean {
  return !reachable && startWithApp !== false;
}

/** Extract the port from a `host:port` socket address (e.g. `127.0.0.1:1053`). */
export function portFromAddr(addr: string | undefined): number {
  if (!addr) return 0;
  const port = Number(addr.slice(addr.lastIndexOf(":") + 1));
  return Number.isInteger(port) ? port : 0;
}

/** The update status line in the About section. */
export interface UpdateHeadline {
  tone: "ok" | "available" | "unverified" | "none";
  title: string;
  detail: string;
  /** The current / latest stable / latest edge figures, shown on hover. */
  tooltip: string | null;
}

/** The note for a build on a pre-release ahead of the stable channel. */
export function prereleaseNote(): string {
  return t("updates.prereleaseNote");
}

/**
 * The About section's update headline. A status that was never checked (no
 * timestamp and no figures) reads as "Not checked yet", or asks for the daemon
 * when it is down. An unverified check comes before an available update: the
 * cached figures may still say one is available, but staging would fail the
 * same signature check. `now` (epoch seconds) pins the "Last checked" age in
 * tests.
 */
export function updateHeadline(
  s: UpdateStatusResponse | null,
  opts: { running: boolean; applying: boolean; now?: number },
): UpdateHeadline {
  const none: UpdateHeadline = {
    tone: "none",
    title: opts.running ? t("updates.notChecked") : t("updates.startDaemonToCheck"),
    detail: "",
    tooltip: null,
  };
  if (!s) return none;
  const tooltip = t("updates.tooltip", {
    current: s.current,
    stable: s.latest_stable ?? "-",
    edge: s.latest_edge ?? "-",
  });
  if (s.source === "unverified") {
    return {
      tone: "unverified",
      title: t("updates.toastUnverifiedTitle"),
      detail: t("updates.toastUnverifiedDetail"),
      tooltip,
    };
  }
  if (!s.checked_at_epoch && !s.latest_stable && !s.latest_edge) return { ...none, tooltip };
  if (s.available && s.target) {
    return {
      tone: "available",
      title: t("updates.available", { version: s.target }),
      detail: opts.applying
        ? t("updates.applying", { version: s.target })
        : t("updates.availableDetail", { current: s.current }),
      tooltip,
    };
  }
  const checked = s.checked_at_epoch
    ? t("updates.lastChecked", { ago: humaniseAgo(s.checked_at_epoch, opts.now) })
    : "";
  const detail = s.ahead_of_stable ? `${prereleaseNote()}${checked ? ` ${checked}` : ""}` : checked;
  return { tone: "ok", title: t("updates.upToDate"), detail, tooltip };
}

/** A warning shown at the top of the Settings column. */
export interface SettingsBanner {
  id: "daemon-approval" | "gui-approval" | "web-unbound" | "dns-unbound";
  tone: "warning" | "destructive";
  title: string;
  body: string;
  /** Whether the banner offers "Open Login Items". */
  loginItems: boolean;
}

/**
 * The Settings banners, in display order: the two macOS Login-Items approvals,
 * then the daemon's unbound web and DNS ports. Pass a null `report` while the
 * daemon is down so stale port warnings don't linger.
 */
export function settingsBanners(
  autostart: AutostartState | null,
  report: StatusReport | null,
): SettingsBanner[] {
  const out: SettingsBanner[] = [];
  if (autostart?.daemonPendingApproval) {
    out.push({
      id: "daemon-approval",
      tone: "warning",
      title: t("settings.banners.daemonApprovalTitle"),
      body: t("settings.banners.daemonApprovalBody"),
      loginItems: true,
    });
  }
  if (autostart?.guiPendingApproval) {
    out.push({
      id: "gui-approval",
      tone: "warning",
      title: t("settings.banners.guiApprovalTitle"),
      body: t("settings.banners.guiApprovalBody"),
      loginItems: true,
    });
  }
  const web = report?.web_unbound;
  if (web) {
    out.push({
      id: "web-unbound",
      tone: "destructive",
      title: t("settings.banners.webUnboundTitle"),
      body: t("settings.banners.webUnboundBody", { http: web.http, https: web.https }),
      loginItems: false,
    });
  }
  const dns = report?.dns_unbound;
  if (report && dns != null) {
    out.push({
      id: "dns-unbound",
      tone: "destructive",
      title: t("settings.banners.dnsUnboundTitle", { tld: report.tld }),
      body: t("settings.banners.dnsUnboundBody", { port: dns }),
      loginItems: false,
    });
  }
  return out;
}
