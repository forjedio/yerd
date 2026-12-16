import { computed, ref, watch, type ComputedRef, type Ref } from "vue";

import { useDaemon } from "@/composables/useDaemon";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import {
  elevate,
  elevateAll,
  elevateResolverPorts,
  IpcError,
  trustCa,
  unelevate,
  untrustCa,
} from "@/ipc/client";
import type { ElevateTarget } from "@/ipc/types";
import { type PrivilegeItem, privilegeItems } from "@/lib/elevation";

/**
 * OS-privilege actions (Fix all, Fix one, Revert behind a confirm) over the
 * shared daemon report, shared by the Welcome screen's EnvironmentCard and the
 * Doctor screen so both run the same elevation paths.
 */

/** Copy for the Revert confirm; `note` is a secondary line under the body. */
export interface UnelevateCopy {
  title: string;
  body: string;
  note?: string;
}

function unelevateCopyFor(target: ElevateTarget, tld: string): UnelevateCopy {
  switch (target) {
    case "trust":
      return {
        title: t("elevation.untrustTitle"),
        body: t("elevation.untrustBody", { tld }),
        note: t("elevation.untrustNote"),
      };
    case "resolver":
      return {
        title: t("elevation.removeResolverTitle", { tld }),
        body: t("elevation.removeResolverBody", { tld }),
      };
    case "ports":
      return {
        title: t("elevation.removePortsTitle"),
        body: t("elevation.removePortsBody"),
      };
  }
}

/** What `useElevation` exposes. */
export interface Elevation {
  /** In-app elevation exists on macOS and Linux only. */
  canElevate: ComputedRef<boolean>;
  /** The in-flight action, e.g. `elevate:all`, `elevate:trust`, `unelevate:ports`. */
  busy: Ref<string | null>;
  items: ComputedRef<PrivilegeItem[]>;
  anyFixable: ComputedRef<boolean>;
  fixableCount: ComputedRef<number>;
  fixAll: () => Promise<void>;
  elevateOne: (target: ElevateTarget) => Promise<void>;
  unelevateOpen: Ref<boolean>;
  unelevateCopy: ComputedRef<UnelevateCopy | null>;
  openUnelevate: (target: ElevateTarget) => void;
  /** Runs the pending revert; callers close the confirm first. */
  confirmUnelevate: () => Promise<void>;
}

/** `onSettled` runs after every elevation or revert, success or failure. */
export function useElevation(opts: { onSettled?: () => void } = {}): Elevation {
  const { report, refresh: refreshStatus } = useDaemon();
  const tld = useTld();
  const toast = useToast();
  const { platform, isMac } = usePlatform();
  void loadPlatform();

  const busy = ref<string | null>(null);
  const systemTrustRemains = ref(false);
  const canElevate = computed(() => platform.value === "linux" || platform.value === "macos");

  const items = computed<PrivilegeItem[]>(() =>
    report.value ? privilegeItems(report.value, isMac.value, systemTrustRemains.value) : [],
  );
  const fixableCount = computed(() => items.value.filter((i) => i.fixable).length);
  const anyFixable = computed(() => fixableCount.value > 0);

  watch(
    () => report.value?.ca.trusted_system,
    (trusted) => {
      if (trusted !== true) systemTrustRemains.value = false;
    },
  );

  /** Trust the CA: macOS uses the in-process user-domain path; elsewhere the CLI. */
  async function trustStep(): Promise<void> {
    if (isMac.value) {
      await trustCa();
      systemTrustRemains.value = false;
    } else {
      await elevate("trust");
    }
  }

  /**
   * On macOS, CA trust is in-process (user domain, no root) and prompts as
   * "Yerd"; resolver and ports both need root, so they share ONE osascript
   * prompt. The two steps run independently so cancelling the root prompt
   * doesn't mark the trust step failed.
   */
  /** The macOS Fix all steps for what still needs fixing: trust on its own
   *  (its own keychain prompt), then resolver and ports batched into one
   *  password prompt when both need it, else whichever one does. */
  function macFixAllSteps(
    needed: Set<ElevateTarget>,
  ): { label: string; run: () => Promise<unknown> }[] {
    const steps: { label: string; run: () => Promise<unknown> }[] = [];
    if (needed.has("trust")) {
      steps.push({ label: t("elevation.stepTrust"), run: () => trustStep() });
    }
    if (needed.has("resolver") && needed.has("ports")) {
      steps.push({ label: t("elevation.stepResolverPorts"), run: () => elevateResolverPorts() });
    } else if (needed.has("resolver")) {
      steps.push({ label: t("elevation.stepResolver"), run: () => elevate("resolver") });
    } else if (needed.has("ports")) {
      steps.push({ label: t("elevation.stepPorts"), run: () => elevate("ports") });
    }
    return steps;
  }

  async function fixAll(): Promise<void> {
    if (busy.value) return;
    busy.value = "elevate:all";
    try {
      if (isMac.value) {
        const steps = macFixAllSteps(new Set(items.value.filter((i) => i.fixable).map((i) => i.target)));
        const failed: string[] = [];
        for (const s of steps) {
          try {
            await s.run();
          } catch (e) {
            failed.push(`${s.label}: ${(e as IpcError).message}`);
          }
        }
        if (failed.length === 0) {
          toast.success(t("elevation.grantedAll"));
        } else if (failed.length === steps.length) {
          toast.error(t("elevation.failed"), failed.join("; "));
        } else {
          toast.info(
            t("elevation.partlyDone"),
            t("elevation.partlyDoneDetail", { failures: failed.join("; ") }),
          );
        }
      } else {
        await elevateAll();
        toast.success(t("elevation.grantedAll"));
      }
    } catch (e) {
      toast.error(t("elevation.failed"), (e as IpcError).message);
    } finally {
      busy.value = null;
      await refreshStatus();
      opts.onSettled?.();
    }
  }

  async function elevateOne(target: ElevateTarget): Promise<void> {
    if (busy.value) return;
    busy.value = `elevate:${target}`;
    try {
      if (target === "trust") {
        await trustStep();
      } else {
        await elevate(target);
      }
      toast.success(t("elevation.grantedOne"));
    } catch (e) {
      toast.error(t("elevation.failed"), (e as IpcError).message);
    } finally {
      busy.value = null;
      await refreshStatus();
      opts.onSettled?.();
    }
  }

  const unelevateOpen = ref(false);
  const pendingUnelevate = ref<ElevateTarget | null>(null);
  const unelevateCopy = computed(() =>
    pendingUnelevate.value ? unelevateCopyFor(pendingUnelevate.value, tld.value) : null,
  );

  function openUnelevate(target: ElevateTarget): void {
    pendingUnelevate.value = target;
    unelevateOpen.value = true;
  }

  async function confirmUnelevate(): Promise<void> {
    if (busy.value) return;
    const target = pendingUnelevate.value;
    if (!target) return;
    busy.value = `unelevate:${target}`;
    try {
      if (target === "trust" && isMac.value) {
        const residual = await untrustCa();
        systemTrustRemains.value = residual;
        if (residual) {
          toast.info(t("elevation.removedForUser"), t("elevation.removedForUserDetail"));
        } else {
          toast.success(t("elevation.reverted"));
        }
      } else {
        await unelevate(target);
        toast.success(t("elevation.reverted"));
      }
    } catch (e) {
      toast.error(t("elevation.revertFailed"), (e as IpcError).message);
    } finally {
      busy.value = null;
      pendingUnelevate.value = null;
      await refreshStatus();
      opts.onSettled?.();
    }
  }

  return {
    canElevate,
    busy,
    items,
    anyFixable,
    fixableCount,
    fixAll,
    elevateOne,
    unelevateOpen,
    unelevateCopy,
    openUnelevate,
    confirmUnelevate,
  };
}
