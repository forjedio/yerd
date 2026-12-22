import { restartAndAwait } from "@/composables/restartAndAwait";
import { useDaemon } from "@/composables/useDaemon";
import { t } from "@/i18n";
import { IpcError, setDnsPort, setDumpsPort, setFallbackPorts, setMailPort } from "@/ipc/client";

/**
 * Shared logic for editing the daemon's ports (rootless HTTP/HTTPS fallback,
 * DNS, mail, dumps), used by BOTH the Settings "Application Ports" editor and
 * the onboarding degraded-port panel so the validate → save → restart → re-check
 * flow can't diverge between them. The restart itself is
 * {@link restartAndAwait}, which explains how completion is detected.
 */

/** Minimum for the rootless HTTP/HTTPS fallback pair - a privileged port like
 *  80/443 would itself need elevation, which the fallback exists to avoid. */
export const MIN_PORT = 1024;
export const MAX_PORT = 65535;
/** Minimum for the DNS/mail/dumps loopback ports, which may legitimately be
 *  below 1024 (the daemon binds them directly, no elevation involved). */
export const MIN_LOOPBACK_PORT = 1;

export interface SaveResult {
  /** True once the daemon came back up without the changed port still degraded. */
  ok: boolean;
  /** A user-facing reason when `ok` is false. */
  message?: string;
}

/** A set of port changes to apply. Omit a field to leave that port untouched. */
export interface PortChanges {
  /** Rootless HTTP/HTTPS fallback pair. */
  web?: { http: number; https: number };
  /** DNS responder port. */
  dns?: number;
  /** Mail-capture SMTP port. */
  mail?: number;
  /** Dump-server port. */
  dumps?: number;
}

export function useFallbackPorts() {
  const { report, connected, refresh, setRestarting } = useDaemon();

  /**
   * Validate a candidate fallback pair. Returns an error string to show the
   * user, or `null` when the pair is acceptable. Mirrors the daemon's own
   * `validate()`.
   */
  function validate(http: number, https: number): string | null {
    for (const p of [http, https]) {
      if (!Number.isInteger(p) || p < MIN_PORT || p > MAX_PORT) {
        return t("fallbackPorts.webRange", { min: MIN_PORT, max: MAX_PORT });
      }
    }
    if (http === https) {
      return t("fallbackPorts.webSame");
    }
    return null;
  }

  /** Validate a single loopback port (DNS/mail/dumps): a whole number 1-65535. */
  function validateLoopback(label: string, port: number): string | null {
    if (!Number.isInteger(port) || port < MIN_LOOPBACK_PORT || port > MAX_PORT) {
      return t("fallbackPorts.loopbackRange", { label, min: MIN_LOOPBACK_PORT, max: MAX_PORT });
    }
    return null;
  }

  /**
   * Persist a set of port changes and restart the daemon, then wait for it to
   * come back and report whether the changed ports are now bound. The daemon
   * rejects invalid changes (thrown `IpcError`) - surfaced as `{ ok: false }`
   * with its message; the caller never has to try/catch.
   */
  async function applyAndRestart(changes: PortChanges): Promise<SaveResult> {
    // 1. Pre-validate everything BEFORE any IPC call, so a bad value never
    //    persists a partial change.
    if (changes.web) {
      const err = validate(changes.web.http, changes.web.https);
      if (err) return { ok: false, message: err };
    }
    if (changes.dns != null) {
      const err = validateLoopback("DNS", changes.dns);
      if (err) return { ok: false, message: err };
    }
    if (changes.mail != null) {
      const err = validateLoopback(t("fallbackPorts.labelMail"), changes.mail);
      if (err) return { ok: false, message: err };
    }
    if (changes.dumps != null) {
      const err = validateLoopback(t("fallbackPorts.labelDumps"), changes.dumps);
      if (err) return { ok: false, message: err };
    }

    // 2. Apply the setters. Order matters: `setDumpsPort` is the only setter
    //    that test-binds at call time (can throw PortInUse), so do it FIRST -
    //    a busy dumps port then aborts before any other config is written to
    //    disk. The rest only clone→validate→save (fail only on a disk error).
    try {
      if (changes.dumps != null) await setDumpsPort(changes.dumps);
      if (changes.web) await setFallbackPorts(changes.web.http, changes.web.https);
      if (changes.dns != null) await setDnsPort(changes.dns);
      if (changes.mail != null) await setMailPort(changes.mail);
    } catch (e) {
      return { ok: false, message: (e as IpcError).message };
    }

    // 3. Restart and wait for the new process.
    const restart = await restartAndAwait({ report, connected, refresh, setRestarting });
    if (!restart.ok) {
      return { ok: false, message: restart.message ?? t("fallbackPorts.restartTimeout") };
    }
    const now = report.value;
    if (!now) return { ok: true };

    // 4. Scope the degraded check to what actually changed: a mail/dumps-only
    //    save must not fail just because an *unrelated, pre-existing*
    //    web/DNS conflict is still present.
    if (changes.web && now.web_unbound != null) {
      const u = now.web_unbound;
      return {
        ok: false,
        message: t("fallbackPorts.webStillUnbound", { http: u.http, https: u.https }),
      };
    }
    if (changes.dns != null && now.dns_unbound != null) {
      return {
        ok: false,
        message: t("fallbackPorts.dnsStillUnbound", { port: now.dns_unbound }),
      };
    }
    // Mail has no test-bind and no dedicated `*_unbound` field; detect a busy
    // port via the SMTP listener state (`enabled && !listening` = port busy).
    if (changes.mail != null && now.mail?.enabled === true && now.mail.listening === false) {
      return {
        ok: false,
        message: t("fallbackPorts.mailUnbound", { port: changes.mail }),
      };
    }
    return { ok: true };
  }

  return {
    validate,
    validateLoopback,
    applyAndRestart,
    MIN_PORT,
    MAX_PORT,
  };
}
