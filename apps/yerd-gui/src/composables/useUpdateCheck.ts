import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { computed, onMounted, onUnmounted, ref, type ComputedRef, type Ref } from "vue";

import { useDaemon } from "@/composables/useDaemon";
import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import {
  applyUpdate,
  cachedUpdateStatus,
  checkUpdates,
  IpcError,
  setUpdateChannel,
} from "@/ipc/client";
import type { UpdateChannel, UpdateStatusResponse } from "@/ipc/types";
import { updateHeadline, type UpdateHeadline } from "@/lib/settings";
import { humaniseAgo } from "@/lib/utils";
import { router } from "@/router";

/**
 * Whether an update is being applied. Module-scoped so it survives any About
 * section remount while the app swaps itself out.
 */
const applying = ref(false);

/** How long the "update available" toast stays up: long enough to reach its
 *  View update action. */
const UPDATE_TOAST_TTL_MS = 10_000;

/** The self-update state behind Settings ▸ About, shared by both of its layouts. */
export interface UpdateCheck {
  running: ComputedRef<boolean>;
  channel: Ref<UpdateChannel>;
  status: Ref<UpdateStatusResponse | null>;
  checking: Ref<boolean>;
  applying: Ref<boolean>;
  headline: ComputedRef<UpdateHeadline>;
  /** "4 minutes ago" for the last check, or null when never checked. */
  checkedAgo: ComputedRef<string | null>;
  /** Pre-fill from the daemon's persisted last-check result (no network); a
   *  no-op once a status is shown, so a layout switch doesn't re-fetch it. */
  loadCached: () => Promise<void>;
  /** Re-read the daemon's persisted last-check result even when a status is
   *  already shown, so a result found elsewhere (the tray) replaces a stale one. */
  refreshCached: () => Promise<void>;
  /** A live check; `notify` toasts the outcome (an explicit "Check now"). */
  check: (notify?: boolean) => Promise<void>;
  /** Download, verify and apply the update on the current channel. */
  apply: () => Promise<void>;
  /** Persist a channel (optimistically, reverting on failure), then re-check. */
  changeChannel: (value: string) => Promise<void>;
}

/**
 * The About section's update flow. The Settings view owns one instance and
 * hands it to whichever About layout is showing, so crossing the wide
 * breakpoint mid-check keeps the spinner and the fresh result.
 */
export function useUpdateCheck(): UpdateCheck {
  const toast = useToast();
  const { connected } = useDaemon();
  const running = computed(() => connected.value === true);

  const channel = ref<UpdateChannel>("stable");
  const status = ref<UpdateStatusResponse | null>(null);
  const checking = ref(false);

  /**
   * Set once a live check or channel change starts, so the slower cached
   * prefetch can't clobber fresher state when it resolves later.
   */
  let liveFlow = false;

  /**
   * Monotonic guard for overlapping live checks: the channel picker stays
   * enabled mid-check, so only the latest check may commit, toast or clear the
   * spinner.
   */
  let checkSeq = 0;

  const headline = computed(() =>
    updateHeadline(status.value, { running: running.value, applying: applying.value }),
  );

  const checkedAgo = computed(() => {
    const at = status.value?.checked_at_epoch;
    return at ? humaniseAgo(at) : null;
  });

  async function loadCached(): Promise<void> {
    if (status.value || liveFlow) return;
    const s = await cachedUpdateStatus().catch(() => null);
    if (!s || liveFlow) return;
    status.value = s;
    channel.value = s.channel;
  }

  async function refreshCached(): Promise<void> {
    if (checking.value) return;
    const seq = checkSeq;
    const s = await cachedUpdateStatus().catch(() => null);
    if (!s || checking.value || seq !== checkSeq) return;
    status.value = s;
    channel.value = s.channel;
  }

  /** A `cached` source means the daemon couldn't reach the update server, and
   *  `unverified` that it got a manifest failing its signature check, so the
   *  toast doesn't claim "latest version". `unverified` is checked first, since
   *  a cached "available" or prerelease result would hide it. An available
   *  update's toast links to Settings ▸ About. */
  function notifyResult(s: UpdateStatusResponse): void {
    if (s.source === "unverified") {
      toast.info(t("updates.toastUnverifiedTitle"), t("updates.toastUnverifiedDetail"));
    } else if (s.available && s.target) {
      toast.success(
        t("updates.toastAvailable"),
        t("updates.toastAvailableDetail", { version: s.target }),
        UPDATE_TOAST_TTL_MS,
        { label: t("updates.toastAvailableAction"), run: openAbout },
      );
    } else if (s.ahead_of_stable) {
      toast.info(t("updates.upToDate"), t("updates.toastPrerelease"));
    } else if (s.source === "cached") {
      toast.info(t("updates.toastOfflineTitle"), t("updates.toastOfflineDetail"));
    } else {
      toast.success(t("updates.upToDate"), t("updates.toastLatest"));
    }
  }

  async function check(notify = false): Promise<void> {
    liveFlow = true;
    checking.value = true;
    const seq = ++checkSeq;
    try {
      const s = await checkUpdates();
      if (seq !== checkSeq) return;
      status.value = s;
      channel.value = s.channel;
      if (notify) notifyResult(s);
    } catch (e) {
      if (seq !== checkSeq) return;
      if (notify) toast.error(t("updates.checkFailed"), (e as IpcError).message);
    } finally {
      if (seq === checkSeq) checking.value = false;
    }
  }

  /** The app quits during the swap and the applier relaunches it, so
   *  `applyUpdate` usually never returns; a thrown error means staging failed
   *  (offline, verification, or a non-writable /Applications). */
  async function apply(): Promise<void> {
    applying.value = true;
    try {
      await applyUpdate(channel.value);
    } catch (e) {
      applying.value = false;
      toast.error(t("updates.applyFailed"), (e as IpcError).message);
    }
  }

  async function changeChannel(value: string): Promise<void> {
    if (value !== "stable" && value !== "edge") return;
    liveFlow = true;
    const previous = channel.value;
    channel.value = value;
    try {
      await setUpdateChannel(value);
      await check();
    } catch (e) {
      channel.value = previous;
      toast.error(t("updates.channelFailed"), (e as IpcError).message);
    }
  }

  return {
    running,
    channel,
    status,
    checking,
    applying,
    headline,
    checkedAgo,
    loadCached,
    refreshCached,
    check,
    apply,
    changeChannel,
  };
}

/** The route the tray's "Update Yerd" and "About" items navigate to. */
const ABOUT_ROUTE = "/about";

/** In-app About requests (the update toast's action), delivered to every
 *  mounted `useAboutRequests` caller alongside the tray's. */
const aboutRequestListeners = new Set<() => void>();

/**
 * Navigate to Settings ▸ About, then ask a mounted About section to re-read
 * the daemon's cached status: when Settings is already showing the navigation
 * is a no-op, and its own instance may hold a stale result. A failed
 * navigation leaves the user where they are.
 */
function openAbout(): void {
  router.push(ABOUT_ROUTE).then(
    () => aboutRequestListeners.forEach((listener) => listener()),
    () => undefined,
  );
}

/**
 * Call `onRequest` whenever the tray asks for the About page while the calling
 * view is already mounted. `/about` redirects to the Settings view, so when that
 * view is already showing the navigation is a duplicate and nothing remounts:
 * this is the only signal that the tray found something worth showing. The
 * update toast's View update action raises the same request in-app. Must be
 * called from a component's setup. Outside Tauri (tests) the tray half does
 * nothing.
 */
export function useAboutRequests(onRequest: () => void): void {
  let unlisten: UnlistenFn | undefined;
  let disposed = false;
  onMounted(async () => {
    aboutRequestListeners.add(onRequest);
    try {
      const off = await listen<string>("navigate", (event) => {
        if (event.payload === ABOUT_ROUTE) onRequest();
      });
      if (disposed) off();
      else unlisten = off;
    } catch {
      unlisten = undefined;
    }
  });
  onUnmounted(() => {
    aboutRequestListeners.delete(onRequest);
    disposed = true;
    unlisten?.();
  });
}
