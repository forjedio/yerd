import { t } from "@/i18n";
import type { LanSite, LanWarning, SiteEntry } from "@/ipc/types";

/** Where a site open on the LAN stands right now. */
export type LanSiteState =
  /** Served at its URL. */
  | "serving"
  /** LAN mode is off (or the LAN address is unknown), so nothing listens yet. */
  | "waiting"
  /** LAN mode is on but the port couldn't be bound. */
  | "unbound";

/** The state of an open site, from the daemon's `LanSite`. */
export function lanSiteState(site: LanSite): LanSiteState {
  if (!site.url) return "waiting";
  return site.listening ? "serving" : "unbound";
}

/** The user-facing sentence for one warning. */
export function warningText(w: LanWarning, tld: string): string {
  return w.kind === "local_env_url" ? t("lan.warnEnvUrl", { key: w.key, tld }) : t("lan.warnVite");
}

/** The command that provisions another computer from a remote-setup code. It
 *  checks the script's hash before running it, as `yerd remote-setup` prints. */
export function remoteSetupCommand(url: string, sha256: string): string {
  return (
    `curl -fsS --retry 3 -o yerd-setup.sh '${url}' && ` +
    `[ "$(openssl dgst -sha256 -r yerd-setup.sh | cut -d' ' -f1)" = "${sha256}" ] && ` +
    "sudo bash yerd-setup.sh"
  );
}

/** The macOS command that forwards LAN traffic on ports 80 and 443 to Yerd, as
 *  `yerd lan enable` prints it. The GUI has no elevation flow for it yet. */
export const ELEVATE_LAN_COMMAND = "sudo yerd elevate lan";

/** Whole minutes left on a remote-setup code that expires at `deadlineMs`,
 *  rounded up so "1 min" shows until the end. `null` once the code has expired. */
export function codeMinutesLeft(deadlineMs: number, nowMs: number): number | null {
  const left = deadlineMs - nowMs;
  return left > 0 ? Math.ceil(left / 60_000) : null;
}

/** Sites that could be opened on the LAN: every site not already open, by name. */
export function openableSites(sites: SiteEntry[], open: LanSite[]): string[] {
  const taken = new Set(open.map((s) => s.site));
  return sites
    .map((s) => s.name)
    .filter((name) => !taken.has(name))
    .sort((a, b) => a.localeCompare(b));
}
