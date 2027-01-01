<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { FileInput, FolderMinus, FolderPlus, Layers, Plus, SearchX, Trash2 } from "lucide-vue-next";

import NewSiteDialog from "@/components/site-create/NewSiteDialog.vue";
import AddWorktreeDialog from "@/components/sites/AddWorktreeDialog.vue";
import BulkImportDialog from "@/components/sites/BulkImportDialog.vue";
import ImportSettingsDialog from "@/components/sites/ImportSettingsDialog.vue";
import LinkFolderDialog, { type LinkRequest } from "@/components/sites/LinkFolderDialog.vue";
import ProcessTrustDialog, { type ProcessTrustChoice } from "@/components/sites/ProcessTrustDialog.vue";
import RemoveWorktreeDialog from "@/components/sites/RemoveWorktreeDialog.vue";
import SiteFilterChips from "@/components/sites/SiteFilterChips.vue";
import SiteInspector from "@/components/sites/SiteInspector.vue";
import SitesEmptyState from "@/components/sites/SitesEmptyState.vue";
import SitesList from "@/components/sites/SitesList.vue";
import SitesWarningStrip from "@/components/sites/SitesWarningStrip.vue";
import PageHeader from "@/components/PageHeader.vue";
import AsyncState from "@/components/ui/AsyncState.vue";
import Button from "@/components/ui/Button.vue";
import ConfirmDialog from "@/components/ui/ConfirmDialog.vue";
import Input from "@/components/ui/Input.vue";
import Modal from "@/components/ui/Modal.vue";
import { registerViewActions } from "@/lib/shortcuts/useViewActions";
import { sitesIntent, sitesSelectIntent } from "@/lib/shortcuts/sitesIntent";
import { openTerminalAt } from "@/lib/externalAppChoice";
import { asProjectConfig, type MigrationChoice, toolLabel, toolsLabel } from "@/lib/migration";
import { matchesSiteFilter } from "@/lib/siteFilter";
import { slugifySiteName } from "@/lib/siteName";
import {
  asciiLower,
  buildSections,
  type ChipKey,
  groupNameAvailable,
  matchesChip,
  memberGroup,
  parentDir,
  siteAtPath,
  siteChips,
  siteWarnings,
  tildify,
} from "@/lib/sites";
import { useSitesGroupState } from "@/lib/sitesGroupState";
import { siteHost, siteUrl } from "@/lib/siteUrl";
import { copyUrlWithToast, toastOnError } from "@/lib/toastActions";
import { useDaemon } from "@/composables/useDaemon";
import { useOperations } from "@/composables/useOperations";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { usePoll } from "@/composables/usePoll";
import { useResource } from "@/composables/useResource";
import { openSiteInEditor } from "@/composables/useSiteEditor";
import { useTld } from "@/composables/useTld";
import { useToast } from "@/composables/useToast";
import { useWideLayout } from "@/composables/useWideLayout";
import {
  applyMigration,
  applyProjectConfig,
  clearPhp,
  createGroup,
  deleteGroup,
  exportProjectConfig,
  IpcError,
  link,
  migrationCandidates,
  nodeSites,
  openInBrowser,
  openPath,
  park,
  pickDirectory,
  pollJobToEnd,
  projectConfigDraft,
  renameGroup,
  setGroupOrder,
  setPhp,
  setSecure,
  setSiteFavourite,
  setSiteGroup,
  setWebRoot,
  setWordpressAutoLogin,
  setFrontController,
  sitesAndParked,
  listTunnelProviders,
  startQuickTunnel,
  stopTunnel,
  tunnelStatus,
  unlink,
  unpark,
} from "@/ipc/client";
import type {
  GroupsState,
  MigrationCandidate,
  MigrationTool,
  ProjectConfig,
  Site,
  SiteEntry,
} from "@/ipc/types";
import { checkProviderStart, cleanupFailedMessage, cleanupUnknownMessage, siteShare, unsupportedProviderMessage } from "@/lib/share";

const { t } = useI18n();
const toast = useToast();
const operations = useOperations();
const { report } = useDaemon();
const { home, supportsPathInstall } = usePlatform();

// Cached SWR resource shared with the Overview and the command palette (same
// "sites" key + fetcher), so revisits render instantly instead of flashing.
const { data, loading, error: resourceError, refresh: load } = useResource(
  "sites",
  sitesAndParked,
);
usePoll(() => load(), 5000);
const sites = computed(() => data.value?.sites ?? []);
const parked = computed(() => data.value?.parked ?? []);
// Surface a load failure only when nothing is cached to show; a failed
// background revalidation keeps the last-good list and never masks it.
const error = computed(() => (data.value ? null : (resourceError.value?.message ?? null)));
const rowBusy = ref<string | null>(null);

const tld = useTld();
const phpVersionList = computed(() => (report.value?.php ?? []).map((p) => p.version));
const defaultPhp = computed(() => report.value?.default_php ?? "");
const warnings = computed(() => siteWarnings(report.value));

// ── layout: list + inspector side by side when wide, table + drawer otherwise ──
const wide = useWideLayout();

// ── Node column (table only): loaded when the table shows and after mutations ──
const { data: nodeData, refresh: refreshNodeSites } = useResource("node-sites", nodeSites, {
  immediate: false,
});
const nodeVersions = computed<Record<string, string>>(() =>
  Object.fromEntries(
    (nodeData.value ?? [])
      .filter((n) => n.effective)
      .map((n) => [n.site, n.effective as string]),
  ),
);
watch(
  wide,
  (isWide) => {
    if (!isWide) void refreshNodeSites();
  },
  { immediate: true },
);

/** Refetch the Node column, only while the table shows it. */
function refreshNodeColumn(): void {
  if (!wide.value) void refreshNodeSites({ force: true });
}

/** Refetch after a write: the site list always, the Node column when it shows. */
async function reload(): Promise<void> {
  await load({ force: true });
  refreshNodeColumn();
}

// ── other tools' settings (Herd, Valet, Lerd, Flock, EnvKit) ──
/** The tools with settings for each site that has no `.yerd.toml`, by site
 *  name. Refreshed on mount and after a write that can change it, never from
 *  the 5 s poll: each refresh reads the other tools' files. */
const importable = ref<Record<string, MigrationTool[]>>({});

function byName(candidates: MigrationCandidate[]): Record<string, MigrationTool[]> {
  return Object.fromEntries(candidates.map((c) => [c.site, c.tools]));
}

/** An older daemon, or one that can't read the other tools, yields nothing. */
async function refreshCandidates(): Promise<void> {
  try {
    importable.value = byName((await migrationCandidates()).candidates);
  } catch {
    importable.value = {};
  }
}

/** Whether a site-scoped mutation is in flight for `name`. Matches the exact
 *  `edit:`/`unlink:` tokens rather than a `:${name}` suffix, so a group op
 *  (`group:<name>`) can't spuriously spin a same-named site's row. */
function siteBusy(name: string): boolean {
  return rowBusy.value === `edit:${name}` || rowBusy.value === `unlink:${name}`;
}

// ── site groups ──
const emptyGroups: GroupsState = { order: [], members: {} };
const groups = computed<GroupsState>(() => data.value?.groups ?? emptyGroups);
const hasGroups = computed(() => groups.value.order.length > 0);
const { rename: renameCollapse } = useSitesGroupState();

/** A site's current, sanitised group membership: the canonical `order` casing
 *  (matched ASCII-case-insensitively, like the daemon), or "" when ungrouped or
 *  the stored group no longer exists. */
function currentGroupOf(name: string): string {
  const g = memberGroup(groups.value, name);
  if (!g) return "";
  return groups.value.order.find((o) => asciiLower(o) === asciiLower(g)) ?? "";
}

// ── filtering ──
const activeChip = ref<ChipKey>("all");
const siteFilter = ref("");
const chipsRef = ref<InstanceType<typeof SiteFilterChips> | null>(null);
const chips = computed(() => siteChips(sites.value, defaultPhp.value));
const filtering = computed(() => siteFilter.value.trim() !== "" || activeChip.value !== "all");

watch(chips, (list) => {
  if (!list.some((c) => c.key === activeChip.value)) activeChip.value = "all";
});

const filteredSites = computed(() =>
  sites.value
    .filter((s) => matchesChip(s, activeChip.value, defaultPhp.value))
    .filter((s) => matchesSiteFilter(s, tld.value, siteFilter.value, home.value)),
);

const sections = computed(() =>
  buildSections({
    sites: filteredSites.value,
    groups: groups.value,
    parked: parked.value,
    filtering: filtering.value,
  }),
);

const visibleNames = computed(() => sections.value.flatMap((s) => s.sites.map((x) => x.name)));
const noMatch = computed(() => filtering.value && visibleNames.value.length === 0);
const isEmpty = computed(
  () => sites.value.length === 0 && parked.value.length === 0 && !hasGroups.value,
);
const createSlug = computed(() => slugifySiteName(siteFilter.value.trim()));

function clearFilter(): void {
  siteFilter.value = "";
  activeChip.value = "all";
}

// ── selection ──
const selectedName = ref<string | null>(null);
const drawerOpen = ref(false);
const selectedSite = computed<SiteEntry | null>(() =>
  selectedName.value ? (sites.value.find((s) => s.name === selectedName.value) ?? null) : null,
);

/** The wide layout always inspects a site: it picks the first visible one when
 *  nothing is selected or the selection no longer exists. A selection that a
 *  chip or query merely hides stays put, so an edit that drops the site out of
 *  the filter never retargets the inspector (and the next click) to another. */
watch(
  [visibleNames, wide, selectedSite],
  ([names, isWide, current]) => {
    if (!isWide || current) return;
    selectedName.value = names[0] ?? null;
  },
  { immediate: true },
);

watch(selectedSite, (site) => {
  if (!site) drawerOpen.value = false;
});

watch(wide, (isWide) => {
  if (isWide) drawerOpen.value = false;
});

function selectSite(name: string): void {
  selectedName.value = name;
}

function activateSite(name: string): void {
  selectedName.value = name;
  drawerOpen.value = true;
}

/** The parked root serving a site, or null for a linked or unmatched one. */
function parentDirOf(site: SiteEntry): string | null {
  if (site.kind !== "parked") return null;
  const dir = parentDir(site.document_root);
  return parked.value.includes(dir) ? dir : null;
}

function siteByName(name: string): SiteEntry | undefined {
  return sites.value.find((s) => s.name === name);
}

function toggleFavouriteByName(name: string): void {
  const site = siteByName(name);
  if (site) void toggleFavourite(site);
}

/** A row's PHP pill. Ignored while another row edit is in flight, since `rowBusy` tracks one row. */
function changePhpByName(name: string, version: string): void {
  if (rowBusy.value) return;
  const site = siteByName(name);
  if (site) void changeSitePhp(site, version);
}

// ── list keyboard actions ──
async function openSite(name: string): Promise<void> {
  const site = siteByName(name);
  if (!site) return;
  await toastOnError(t("sites.view.openSiteFailed"), () => openInBrowser(siteUrl(site, report.value)));
}

function openEditorFor(name: string): void {
  if (supportsPathInstall.value) void openSiteInEditor(name);
}

async function openTerminalFor(name: string): Promise<void> {
  const site = siteByName(name);
  if (!site) return;
  await openTerminalAt(site.document_root, t("sites.view.openTerminalFailed"));
}

async function copyUrlOf(name: string): Promise<void> {
  const site = siteByName(name);
  if (!site) return;
  await copyUrlWithToast(siteUrl(site, report.value));
}

async function revealDir(dir: string): Promise<void> {
  await toastOnError(t("sites.view.revealFailed"), () => openPath(dir));
}

// ── site mutations ──
async function toggleSecure(site: Site): Promise<void> {
  const next = !site.secure;
  rowBusy.value = `edit:${site.name}`;
  try {
    await setSecure(site.name, next);
    toast.success(
      next
        ? t("sites.view.httpsEnabled", { domain: `${site.name}.${tld.value}` })
        : t("sites.view.httpsDisabled", { domain: `${site.name}.${tld.value}` }),
    );
    await reload();
  } catch (e) {
    toast.error(t("sites.view.httpsFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

async function changeSitePhp(site: SiteEntry, version: string): Promise<void> {
  if (version === site.php && site.php_pinned) return;
  rowBusy.value = `edit:${site.name}`;
  try {
    await setPhp(site.name, version);
    toast.success(t("sites.view.phpSelected", { version, site: site.name }));
    await reload();
  } catch (e) {
    toast.error(t("sites.view.phpFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

async function clearSitePhp(site: SiteEntry): Promise<void> {
  rowBusy.value = `edit:${site.name}`;
  try {
    await clearPhp(site.name);
    toast.success(t("sites.view.phpFollowsDefault", { site: site.name }));
    await reload();
  } catch (e) {
    toast.error(t("sites.view.phpFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

async function changeSiteWebRoot(site: SiteEntry, path: string): Promise<void> {
  const current = site.web_subpath ?? "";
  if (path === current) return;
  rowBusy.value = `edit:${site.name}`;
  try {
    await setWebRoot(site.name, path === "" ? null : path);
    toast.success(
      path === ""
        ? t("sites.view.webRootReset", { site: site.name })
        : t("sites.view.webRootChanged", { site: site.name }),
    );
    await reload();
  } catch (e) {
    toast.error(t("sites.view.webRootFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

async function toggleFrontController(site: SiteEntry, enabled: boolean): Promise<void> {
  if (enabled === site.uses_front_controller) return;
  rowBusy.value = `edit:${site.name}`;
  try {
    await setFrontController(site.name, enabled);
    toast.success(
      enabled
        ? t("sites.view.frontControllerEnabled", { site: site.name })
        : t("sites.view.frontControllerDisabled", { site: site.name }),
    );
    await reload();
  } catch (e) {
    toast.error(t("sites.view.frontControllerFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

async function toggleFavourite(site: SiteEntry): Promise<void> {
  const next = !site.favourite;
  rowBusy.value = `edit:${site.name}`;
  try {
    await setSiteFavourite(site.name, next);
    toast.success(next ? t("sites.view.starred", { site: site.name }) : t("sites.view.unstarred", { site: site.name }));
    await load({ force: true });
  } catch (e) {
    toast.error(t("sites.view.favouriteFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

/** Swap a group with its neighbour. It always reconciles with the daemon's
 *  actual group set afterwards: on a permutation rejection (a group added or
 *  removed in another window) that drops the stale section instead of leaving it
 *  stuck until an unrelated refresh. */
async function moveGroup(name: string, dir: -1 | 1): Promise<void> {
  const order = [...groups.value.order];
  const i = order.indexOf(name);
  const j = i + dir;
  const a = order[i];
  const b = order[j];
  if (a === undefined || b === undefined) return;
  order[i] = b;
  order[j] = a;
  rowBusy.value = `group:${name}`;
  try {
    await setGroupOrder(order);
  } catch (e) {
    toast.error(t("sites.view.reorderFailed"), (e as IpcError).message);
  } finally {
    await load({ force: true });
    rowBusy.value = null;
  }
}

async function changeSiteGroup(site: SiteEntry, group: string): Promise<void> {
  if (group === currentGroupOf(site.name)) return;
  rowBusy.value = `edit:${site.name}`;
  try {
    await setSiteGroup(site.name, group === "" ? null : group);
    toast.success(
      group === ""
        ? t("sites.view.removedFromGroup", { site: site.name })
        : t("sites.view.movedToGroup", { site: site.name, group }),
    );
    await load({ force: true });
  } catch (e) {
    toast.error(t("sites.view.groupFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

/** New group… from Move to group: create it, then move the site into it. */
async function createGroupAndMove(site: SiteEntry, name: string): Promise<void> {
  rowBusy.value = `edit:${site.name}`;
  try {
    await createGroup(name);
  } catch (e) {
    toast.error(t("sites.view.createGroupFailed"), (e as IpcError).message);
    rowBusy.value = null;
    return;
  }
  try {
    await setSiteGroup(site.name, name);
    toast.success(t("sites.view.movedToGroup", { site: site.name, group: name }));
  } catch (e) {
    toast.error(t("sites.view.groupFailed"), (e as IpcError).message);
  } finally {
    await load({ force: true });
    rowBusy.value = null;
  }
}

async function changeWpAutoLogin(
  site: SiteEntry,
  enabled: boolean,
  user: string | null,
): Promise<void> {
  if (enabled === (site.wp_auto_login ?? false) && (user ?? "") === (site.wp_auto_login_user ?? "")) {
    return;
  }
  rowBusy.value = `edit:${site.name}`;
  try {
    await setWordpressAutoLogin(site.name, enabled, user);
    toast.success(
      enabled
        ? t("sites.view.autoLoginEnabled", { site: site.name })
        : t("sites.view.autoLoginDisabled", { site: site.name }),
    );
    await load({ force: true });
  } catch (e) {
    toast.error(t("sites.view.autoLoginFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

// ── create an empty group ──
const createGroupOpen = ref(false);
const createGroupName = ref("");
const createGroupValid = computed(() =>
  groupNameAvailable(createGroupName.value, groups.value.order),
);

function openCreateGroup(): void {
  createGroupName.value = "";
  void nextTick(() => {
    createGroupOpen.value = true;
  });
}

async function confirmCreateGroup(close: () => void): Promise<void> {
  const name = createGroupName.value.trim();
  const wasValid = createGroupValid.value;
  close();
  if (!name || !wasValid) return;
  rowBusy.value = "group:create";
  try {
    await createGroup(name);
    toast.success(t("sites.view.groupCreated", { group: name }));
    await load({ force: true });
  } catch (e) {
    toast.error(t("sites.view.createGroupFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

// ── rename / delete group (one modal: delete is a second step of the same
// "manage group" dialog rather than its own header button + popup) ──
const renameGroupOpen = ref(false);
const renameGroupTarget = ref<string | null>(null);
const renameGroupName = ref("");
const renameGroupConfirmingDelete = ref(false);
const renameGroupValid = computed(() =>
  groupNameAvailable(renameGroupName.value, groups.value.order, renameGroupTarget.value),
);

function openRenameGroup(name: string): void {
  renameGroupTarget.value = name;
  renameGroupName.value = name;
  renameGroupConfirmingDelete.value = false;
  void nextTick(() => {
    renameGroupOpen.value = true;
  });
}

// Validity is captured before close(): Modal's close emits update:open, whose
// listener nulls renameGroupTarget synchronously, which would otherwise flip the
// renameGroupValid computed to false for a case-only rename.
async function confirmRenameGroup(close: () => void): Promise<void> {
  const from = renameGroupTarget.value;
  const to = renameGroupName.value.trim();
  const wasValid = renameGroupValid.value;
  close();
  if (!from || !to || !wasValid || to === from) return;
  rowBusy.value = `group:${from}`;
  try {
    await renameGroup(from, to);
    renameCollapse(from, to);
    toast.success(t("sites.view.groupRenamed", { from, to }));
    await load({ force: true });
  } catch (e) {
    toast.error(t("sites.view.renameGroupFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

async function confirmDeleteGroup(close: () => void): Promise<void> {
  const name = renameGroupTarget.value;
  close();
  if (!name) return;
  rowBusy.value = `group:${name}`;
  try {
    await deleteGroup(name);
    toast.success(t("sites.view.groupDeleted", { group: name }));
    await load({ force: true });
  } catch (e) {
    toast.error(t("sites.view.deleteGroupFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

// ── park / un-park ──
async function onPark(): Promise<void> {
  const dir = await pickDirectory();
  if (!dir) return;
  rowBusy.value = "park";
  try {
    await park(dir);
    toast.success(t("sites.view.parked"), dir);
    await reload();
    void refreshCandidates();
    void offerParkImport(dir);
  } catch (e) {
    toast.error(t("sites.view.parkFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
  }
}

/** After a park, say which of the folder's projects other tools know. The
 *  toast offers the bulk import only for a tool whose setup was found here,
 *  since that imports every site the tool knows, not just this folder. */
async function offerParkImport(dir: string): Promise<void> {
  let found;
  try {
    found = await migrationCandidates(dir);
  } catch {
    return;
  }
  if (!found.candidates.length) return;
  const tools = [...new Set(found.candidates.flatMap((c) => c.tools))];
  const title = t(
    "sites.migration.parkFound",
    { count: found.candidates.length, tools: toolsLabel(tools) },
    found.candidates.length,
  );
  const available = found.bulk_available;
  const bulkTool = tools.find((tool) => available.includes(tool));
  if (!bulkTool) {
    toast.info(title, t("sites.migration.parkEachDetail"), 10000);
    return;
  }
  toast.info(title, t("sites.migration.parkBulkDetail", { tool: toolLabel(bulkTool) }), 15000, {
    label: t("sites.migration.importAction"),
    run: () => openBulkImport(bulkTool),
  });
}

const unparkOpen = ref(false);
const unparkTarget = ref<string | null>(null);

function openUnpark(folder: string): void {
  unparkTarget.value = folder;
  void nextTick(() => {
    unparkOpen.value = true;
  });
}

const unparkCount = computed(() =>
  unparkTarget.value
    ? sites.value.filter((s) => s.kind === "parked" && parentDir(s.document_root) === unparkTarget.value)
        .length
    : 0,
);

const unparkBody = computed(() => {
  const n = unparkCount.value;
  const rest = t("sites.view.unparkRest");
  if (n === 0) return t("sites.view.unparkNone", { rest });
  return t("sites.view.unparkSome", { count: n, rest }, n);
});

const unparkLabel = computed(() => {
  const n = unparkCount.value;
  if (n === 0) return t("sites.view.unparkFolder");
  return t("sites.view.unparkSites", { count: n }, n);
});

async function confirmUnpark(): Promise<void> {
  const folder = unparkTarget.value;
  if (!folder) return;
  rowBusy.value = `unpark:${folder}`;
  try {
    await unpark(folder);
    toast.success(t("sites.view.unparked"), folder);
    await reload();
  } catch (e) {
    toast.error(t("sites.view.unparkFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
    unparkTarget.value = null;
  }
}

// ── link ──
const linkOpen = ref(false);

function openLink(): void {
  void nextTick(() => {
    linkOpen.value = true;
  });
}

/** Link the folder, then apply the PHP version and HTTPS the dialog asked for
 *  (if any: `null` when an unapplied `.yerd.toml` keeps the defaults) where
 *  they differ from what the daemon assigned. Each follow-up failure is
 *  reported on its own; the site stays linked either way. */
async function onLink(request: LinkRequest): Promise<void> {
  const { name, path, php, secure } = request;
  rowBusy.value = "link";
  try {
    if (request.applyProjectFile || request.migration) {
      await applyProjectFile(path, name, request.migration);
      const linked = siteAtPath(sites.value, path);
      if (linked) selectedName.value = linked.name;
      return;
    }
    try {
      await link(name, path);
    } catch (e) {
      toast.error(t("sites.view.linkFailed"), (e as IpcError).message);
      return;
    }
    toast.success(t("sites.view.linked", { site: name }));
    await reload();
    void refreshCandidates();
    selectedName.value = name;
    const site = siteByName(name);
    if (!site) return;
    let changed = false;
    if (php && site.php !== php) {
      try {
        await setPhp(name, php);
        changed = true;
      } catch (e) {
        toast.error(t("sites.view.phpFailed"), (e as IpcError).message);
      }
    }
    if (secure !== null && site.secure !== secure) {
      try {
        await setSecure(name, secure);
        changed = true;
      } catch (e) {
        toast.error(t("sites.view.httpsFailed"), (e as IpcError).message);
      }
    }
    if (changed) await reload();
  } finally {
    rowBusy.value = null;
  }
}

// ── project file (.yerd.toml) ──
const WARNING_PREFIX = "warning:";
const FAILED_PREFIX = "failed:";

function stripPrefix(line: string, prefix: string): string {
  return line.slice(prefix.length).trim();
}

const trustDraft = ref<ProjectConfig | null>(null);
const trustOpen = ref(false);
let trustResolve: ((choice: ProcessTrustChoice) => void) | null = null;
let unmounted = false;

/** Show the file's untrusted processes and wait for the user's answer. After
 *  the view has gone there is nobody to ask, so the answer is Cancel. */
function askProcessTrust(draft: ProjectConfig): Promise<ProcessTrustChoice> {
  trustResolve?.("cancel");
  if (unmounted) return Promise.resolve("cancel");
  trustDraft.value = draft;
  trustOpen.value = true;
  return new Promise((resolve) => {
    trustResolve = resolve;
  });
}

function onTrustDecide(choice: ProcessTrustChoice): void {
  const resolve = trustResolve;
  trustResolve = null;
  trustOpen.value = false;
  resolve?.(choice);
}

/** Apply the `.yerd.toml` in `path` as a daemon job, tracked as an operation,
 *  then toast the outcome: success, success with the job's warnings, or the
 *  job's error with its failed items. A file with processes the site does not
 *  trust yet asks first: Allow sends the draft's digest so they are imported,
 *  Skip applies the rest without them (the job warns), Cancel applies nothing.
 *  With `migration`, another tool's translated settings are written as the
 *  folder's new `.yerd.toml` first; their preview stands in for the draft.
 *  Resolves true when the job succeeded. */
async function applyProjectFile(
  path: string,
  label: string,
  migration: MigrationChoice | null = null,
): Promise<boolean> {
  const opId = `project-apply:${path}`;
  operations.begin({ id: opId, kind: "project-apply", label: t("sites.view.applying", { site: label }) });
  const warnings: string[] = [];
  const failures: string[] = [];
  try {
    const draft = migration ? asProjectConfig(migration.preview) : await projectConfigDraft(path);
    let trust: string | undefined;
    if (draft.processes.length > 0 && !draft.processes_trusted) {
      const choice = await askProcessTrust(draft);
      if (choice === "cancel") return false;
      if (choice === "trust") trust = draft.processes_digest ?? undefined;
    }
    const jobId = await applyProjectConfig(path, trust, migration?.contents);
    const final = await pollJobToEnd(
      jobId,
      (lines) => {
        for (const line of lines) {
          if (line.startsWith(WARNING_PREFIX)) warnings.push(stripPrefix(line, WARNING_PREFIX));
          if (line.startsWith(FAILED_PREFIX)) failures.push(stripPrefix(line, FAILED_PREFIX));
        }
        const latest = lines[lines.length - 1];
        if (latest) operations.update(opId, { detail: latest });
      },
      undefined,
      500,
      5,
    );
    if (final.state !== "succeeded") {
      const reason = final.error || t("sites.view.applyState", { state: final.state });
      toast.error(t("sites.view.applyFailed"), [reason, ...failures].join(". "));
      return false;
    }
    if (warnings.length) {
      toast.info(
        t("sites.view.appliedWarnings", { site: label, count: warnings.length }, warnings.length),
        warnings.join(". "),
        10000,
      );
    } else {
      toast.success(t("sites.view.applied", { site: label }));
    }
    return true;
  } catch (e) {
    toast.error(t("sites.view.applyFailed"), (e as IpcError).message);
    return false;
  } finally {
    operations.end(opId);
    await reload();
    void refreshCandidates();
  }
}

async function applySiteProjectFile(site: SiteEntry): Promise<void> {
  rowBusy.value = `edit:${site.name}`;
  try {
    await applyProjectFile(site.document_root, site.name);
  } finally {
    rowBusy.value = null;
  }
}

const importSettingsOpen = ref(false);
const importSettingsSite = ref<SiteEntry | null>(null);

function openImportSettings(site: SiteEntry): void {
  importSettingsSite.value = site;
  importSettingsOpen.value = true;
}

async function importSiteSettings(site: SiteEntry, choice: MigrationChoice): Promise<void> {
  rowBusy.value = `edit:${site.name}`;
  try {
    await applyProjectFile(site.document_root, site.name, choice);
  } finally {
    rowBusy.value = null;
  }
}

const bulkImportOpen = ref(false);
const bulkImportTool = ref<MigrationTool | null>(null);

function openBulkImport(tool: MigrationTool | null = null): void {
  bulkImportTool.value = tool;
  bulkImportOpen.value = true;
}

/** Run a bulk import as a daemon job, tracked and reported like an apply. */
async function runBulkImport(tool: MigrationTool, trustProcesses: Record<string, string>): Promise<void> {
  const label = toolLabel(tool);
  const opId = `migration:${tool}`;
  operations.begin({ id: opId, kind: "project-apply", label: t("sites.migration.bulk.importing", { tool: label }) });
  const warnings: string[] = [];
  const failures: string[] = [];
  try {
    const jobId = await applyMigration(tool, trustProcesses);
    const final = await pollJobToEnd(
      jobId,
      (lines) => {
        for (const line of lines) {
          if (line.startsWith(WARNING_PREFIX)) warnings.push(stripPrefix(line, WARNING_PREFIX));
          if (line.startsWith(FAILED_PREFIX)) failures.push(stripPrefix(line, FAILED_PREFIX));
        }
        const latest = lines[lines.length - 1];
        if (latest) operations.update(opId, { detail: latest });
      },
      undefined,
      500,
      5,
    );
    if (final.state !== "succeeded") {
      const reason = final.error || t("sites.view.applyState", { state: final.state });
      toast.error(t("sites.migration.bulk.failed", { tool: label }), [reason, ...failures].join(". "));
      return;
    }
    if (warnings.length) {
      toast.info(
        t("sites.migration.bulk.doneWarnings", { tool: label, count: warnings.length }, warnings.length),
        warnings.join(". "),
        10000,
      );
    } else {
      toast.success(t("sites.migration.bulk.done", { tool: label }));
    }
  } catch (e) {
    toast.error(t("sites.migration.bulk.failed", { tool: label }), (e as IpcError).message);
  } finally {
    operations.end(opId);
    await reload();
    void refreshCandidates();
  }
}

async function exportSiteProjectFile(site: SiteEntry): Promise<void> {
  try {
    const written = await exportProjectConfig(site.name);
    toast.success(t("sites.view.exported", { site: site.name }), tildify(written.file, home.value));
  } catch (e) {
    toast.error(t("sites.view.exportFailed"), (e as IpcError).message);
  }
}

// ── remove (unlink) confirm ──
const unlinkOpen = ref(false);
const unlinkTarget = ref<Site | null>(null);

function openUnlink(s: Site): void {
  unlinkTarget.value = s;
  void nextTick(() => {
    unlinkOpen.value = true;
  });
}

async function confirmUnlink(): Promise<void> {
  const s = unlinkTarget.value;
  if (!s) return;
  rowBusy.value = `unlink:${s.name}`;
  try {
    await unlink(s.name);
    toast.success(t("sites.view.removed", { site: s.name }));
    await reload();
  } catch (e) {
    toast.error(t("sites.view.removeFailed"), (e as IpcError).message);
  } finally {
    rowBusy.value = null;
    unlinkTarget.value = null;
  }
}

// ── git worktrees ──
const worktreeOpen = ref(false);
/** The site to add a worktree to, or null while setting one up. */
const worktreeParent = ref<SiteEntry | null>(null);
/** The worktree to set up, or null while adding one. */
const worktreeSetup = ref<SiteEntry | null>(null);
const removeWorktreeOpen = ref(false);
const removeWorktreeTarget = ref<SiteEntry | null>(null);

function openAddWorktree(site: SiteEntry): void {
  worktreeParent.value = site;
  worktreeSetup.value = null;
  worktreeOpen.value = true;
}

function openSetUpWorktree(site: SiteEntry): void {
  worktreeParent.value = null;
  worktreeSetup.value = site;
  worktreeOpen.value = true;
}

function openRemoveWorktree(site: SiteEntry): void {
  removeWorktreeTarget.value = site;
  removeWorktreeOpen.value = true;
}

// ── new site ──
const newSiteOpen = ref(false);
const siteNames = computed(() => sites.value.map((s) => s.name));
const newSiteName = ref<string | undefined>(undefined);

/** Open New site, optionally prefilled. Deferred a tick so a closing menu's
 *  focus restore doesn't fight the dialog. */
function openCreate(opts?: { name?: string }): void {
  newSiteName.value = opts?.name;
  void nextTick(() => {
    newSiteOpen.value = true;
  });
}

async function onCreated(): Promise<void> {
  await reload();
}

onUnmounted(() => {
  unmounted = true;
  onTrustDecide("cancel");
});

onUnmounted(
  registerViewActions({
    create: () => openCreate(),
    find: () => chipsRef.value?.focus(),
    refresh: () => void load(),
  }),
);

function consumeIntent(): void {
  const intent = sitesIntent.value;
  if (!intent) return;
  sitesIntent.value = null;
  if (intent === "link") openLink();
  else if (intent === "create") openCreate();
  else if (intent === "park") void onPark();
}

onMounted(() => {
  void loadPlatform();
  consumeIntent();
  void refreshCandidates();
});
watch(sitesIntent, consumeIntent);

watch(
  [sitesSelectIntent, sites, loading],
  ([name, list, busy]) => {
    if (!name) return;
    const found = list.some((s) => s.name === name);
    if (!found && (busy || data.value === null)) return;
    sitesSelectIntent.value = null;
    if (!found) return;
    if (wide.value) selectSite(name);
    else activateSite(name);
  },
  { immediate: true },
);

/**
 * Publish a site over a Cloudflare Quick Tunnel. The tunnel is then managed
 * (and stopped) from the Integrations page; here we just kick it off and surface
 * the public URL. A missing `cloudflared` surfaces as a daemon error toast that
 * points at Integrations. An older daemon that ignores the default provider and
 * starts Cloudflare instead is reported as an error, and a Cloudflare share it
 * created is stopped again.
 */
const sharing = ref<string | null>(null);
async function shareSitePublicly(s: Site): Promise<void> {
  sharing.value = s.name;
  try {
    const provider = await listTunnelProviders()
      .then((p) => p.default_provider)
      .catch(() => undefined);
    const before =
      provider && provider !== "cloudflare"
        ? await tunnelStatus()
            .then((t) => t.tunnels)
            .catch(() => null)
        : [];
    const r = await startQuickTunnel(s.name, provider);
    const check = checkProviderStart(provider, before, r.tunnels);
    const stray = check.stopCloudflare;
    const cleaned = stray
      ? await stopTunnel(stray, "cloudflare")
          .then(() => true)
          .catch(() => false)
      : true;
    if (check.unsupported && provider) {
      toast.error(t("sites.view.shareFailed", { site: s.name }), unsupportedProviderMessage(provider));
      if (stray && !cleaned) toast.error(t("sites.view.stopStrayFailed", { site: stray }), cleanupFailedMessage(stray));
      if (check.cleanupUnknown) toast.error(t("sites.view.checkCloudflare"), cleanupUnknownMessage());
      return;
    }
    const entry = provider
      ? siteShare(r.tunnels, s.name, provider)
      : (r.tunnels.find((t) => t.site === s.name && t.kind === "quick") ?? null);
    const url = entry?.url;
    if (url) {
      const copied = await navigator.clipboard
        .writeText(url)
        .then(() => true)
        .catch(() => false);
      toast.success(
        t("sites.view.sharing", { site: s.name }),
        copied ? t("sites.view.shareCopied", { url }) : t("sites.view.shareUrl", { url }),
      );
    } else if (entry?.state === "failed") {
      toast.info(
        t("sites.view.sharing", { site: s.name }),
        entry.last_error
          ? t("sites.view.shareRetryingError", { error: entry.last_error })
          : t("sites.view.shareRetrying"),
      );
    } else {
      toast.success(t("sites.view.sharing", { site: s.name }), t("sites.view.shareConnecting"));
    }
    if (entry?.warnings?.length) {
      toast.info(t("sites.view.shareCheck", { site: s.name }), entry.warnings.join("\n"), 10000);
    }
  } catch (e) {
    toast.error(t("sites.view.shareFailed", { site: s.name }), (e as IpcError).message);
  } finally {
    sharing.value = null;
  }
}

const inspectorProps = computed(() => {
  const site = selectedSite.value;
  return {
    site,
    report: report.value ?? null,
    tld: tld.value,
    home: home.value,
    phpVersions: phpVersionList.value,
    defaultPhp: defaultPhp.value,
    groups: groups.value,
    currentGroup: site ? currentGroupOf(site.name) : "",
    busy: site ? siteBusy(site.name) : false,
    sharing: site ? sharing.value === site.name : false,
    parentDir: site ? parentDirOf(site) : null,
    importTools: site ? (importable.value[site.name] ?? []) : [],
  };
});
</script>

<template>
  <div class="flex h-full flex-col">
    <PageHeader :title="$t('nav.sites')" docs="/guide/sites">
      <template #actions>
        <Button variant="outline" size="sm" :disabled="rowBusy === 'park'" @click="onPark">
          <FolderPlus /> {{ $t("sites.view.parkFolder") }}
        </Button>
        <Button
          variant="outline"
          size="sm"
          data-testid="bulk-import-open"
          :class="wide ? undefined : 'w-8 px-0'"
          :title="wide ? undefined : $t('sites.migration.toolbar')"
          :aria-label="wide ? undefined : $t('sites.migration.toolbar')"
          @click="openBulkImport()"
        >
          <FileInput />
          <span v-if="wide">{{ $t("sites.migration.toolbar") }}</span>
        </Button>
        <Button
          variant="outline"
          size="sm"
          :disabled="rowBusy === 'group:create'"
          @click="openCreateGroup"
        >
          <Layers /> {{ $t("sites.view.newGroup") }}
        </Button>
        <Button size="sm" @click="openCreate()"><Plus /> {{ $t("sites.view.newSite") }}</Button>
      </template>
    </PageHeader>

    <SitesWarningStrip v-for="w in warnings" :key="w.key" :warning="w" :compact="!wide" />

    <div class="min-h-0 flex-1">
      <AsyncState :loading="loading" :error="error" :empty="isEmpty" pad="py-16" @retry="load">
        <template #empty>
          <SitesEmptyState
            :tld="tld"
            :parking="rowBusy === 'park'"
            @park="onPark"
            @create="openCreate()"
            @link="openLink"
          />
        </template>

        <div class="flex h-full min-h-0" :data-layout="wide ? 'wide' : 'compact'">
          <div class="flex min-w-0 flex-1 flex-col pl-4 pt-4">
            <SiteFilterChips
              ref="chipsRef"
              class="pr-4"
              v-model="activeChip"
              v-model:query="siteFilter"
              :chips="chips"
            />

            <div
              v-if="noMatch"
              class="flex flex-1 flex-col items-center justify-center px-6 pb-16 text-center"
              data-testid="sites-no-match"
            >
              <SearchX class="size-5 text-muted-foreground" aria-hidden="true" />
              <p class="mt-3 text-[15px] font-semibold">
                {{
                  siteFilter.trim()
                    ? $t("sites.view.nothingMatches", { query: siteFilter.trim() })
                    : $t("sites.view.noFilterMatch")
                }}
              </p>
              <p class="mt-1.5 max-w-[220px] text-[13px] text-muted-foreground">
                {{ $t("sites.view.searchHint") }}
              </p>
              <Button
                v-if="siteFilter.trim() && createSlug"
                variant="outline"
                size="sm"
                class="mt-4"
                @click="openCreate({ name: createSlug })"
              >
                <Plus /> {{ $t("sites.view.createSlug", { domain: `${createSlug}.${tld}` }) }}
              </Button>
              <button
                type="button"
                class="mt-3 text-[13px] font-medium text-brand hover:underline"
                @click="clearFilter"
              >
                {{ $t("sites.view.clearFilter") }}
              </button>
            </div>

            <SitesList
              v-else
              class="mt-1 flex-1"
              :sections="sections"
              :layout="wide ? 'list' : 'table'"
              :selected="selectedName"
              :tld="tld"
              :default-php="defaultPhp"
              :php-versions="phpVersionList"
              :home="home"
              :node-versions="nodeVersions"
              :filtering="filtering"
              :busy="siteBusy"
              :group-busy="rowBusy"
              :group-order="groups.order"
              :importable="importable"
              @select="selectSite"
              @activate="activateSite"
              @open="openSite"
              @editor="openEditorFor"
              @terminal="openTerminalFor"
              @copy-url="copyUrlOf"
              @move-group="moveGroup"
              @edit-group="openRenameGroup"
              @reveal-dir="revealDir"
              @unpark-dir="openUnpark"
              @toggle-favourite="toggleFavouriteByName"
              @change-php="changePhpByName"
            />
          </div>

          <div v-if="wide" class="w-[58%] max-w-[760px] shrink-0 border-l" data-testid="inspector-column">
            <SiteInspector
              v-if="selectedSite"
              mode="panel"
              v-bind="inspectorProps"
              @change-php="changeSitePhp"
              @clear-php="clearSitePhp"
              @change-web-root="changeSiteWebRoot"
              @toggle-secure="toggleSecure"
              @toggle-front-controller="toggleFrontController"
              @change-group="changeSiteGroup"
              @change-wp-auto-login="changeWpAutoLogin"
              @share="shareSitePublicly"
              @unlink="openUnlink"
              @apply-project-file="applySiteProjectFile"
              @export-project-file="exportSiteProjectFile"
              @import-settings="openImportSettings"
              @add-worktree="openAddWorktree"
              @set-up-worktree="openSetUpWorktree"
              @remove-worktree="openRemoveWorktree"
              @domains-changed="reload"
              @toggle-favourite="toggleFavourite"
              @create-group-and-move="createGroupAndMove"
              @unpark="openUnpark"
              @node-changed="refreshNodeColumn"
            />
            <p v-else class="flex h-full items-center justify-center text-[13px] text-faint">
              {{ $t("sites.view.selectSite") }}
            </p>
          </div>
        </div>
      </AsyncState>
    </div>

    <SiteInspector
      v-if="!wide"
      mode="drawer"
      :open="drawerOpen && selectedSite !== null"
      v-bind="inspectorProps"
      @close="drawerOpen = false"
      @change-php="changeSitePhp"
      @clear-php="clearSitePhp"
      @change-web-root="changeSiteWebRoot"
      @toggle-secure="toggleSecure"
      @toggle-front-controller="toggleFrontController"
      @change-group="changeSiteGroup"
      @change-wp-auto-login="changeWpAutoLogin"
      @share="shareSitePublicly"
      @unlink="openUnlink"
      @apply-project-file="applySiteProjectFile"
      @export-project-file="exportSiteProjectFile"
      @import-settings="openImportSettings"
      @add-worktree="openAddWorktree"
      @set-up-worktree="openSetUpWorktree"
      @remove-worktree="openRemoveWorktree"
      @domains-changed="reload"
      @toggle-favourite="toggleFavourite"
      @create-group-and-move="createGroupAndMove"
      @unpark="openUnpark"
      @node-changed="refreshNodeColumn"
    />

    <NewSiteDialog
      v-model:open="newSiteOpen"
      :existing-names="siteNames"
      :parked-folders="parked"
      :php-versions="phpVersionList"
      :default-php="defaultPhp"
      :tld="tld"
      :report="report ?? null"
      :home="home"
      :initial-name="newSiteName"
      @created="onCreated"
      @existing="openLink"
    />

    <AddWorktreeDialog
      v-model:open="worktreeOpen"
      :site="worktreeParent"
      :setup="worktreeSetup"
      :sites="sites"
      :report="report ?? null"
      :tld="tld"
      :refresh="reload"
    />

    <RemoveWorktreeDialog
      v-model:open="removeWorktreeOpen"
      :site="removeWorktreeTarget"
      :tld="tld"
      :home="home"
      @removed="reload"
    />

    <ProcessTrustDialog
      :open="trustOpen"
      :file="trustDraft?.file ?? ''"
      :processes="trustDraft?.processes ?? []"
      @decide="onTrustDecide"
    />

    <ImportSettingsDialog
      v-model:open="importSettingsOpen"
      :site="importSettingsSite"
      @import="importSiteSettings"
    />

    <BulkImportDialog
      v-model:open="bulkImportOpen"
      :home="home"
      :initial-tool="bulkImportTool"
      @import="runBulkImport"
    />

    <LinkFolderDialog
      v-model:open="linkOpen"
      :tld="tld"
      :home="home"
      :php-versions="phpVersionList"
      :default-php="defaultPhp"
      @link="onLink"
    />

    <ConfirmDialog
      v-model:open="unparkOpen"
      :title="$t('sites.view.unparkTitle', { folder: unparkTarget ? tildify(unparkTarget, home) : '' })"
      :confirm-label="unparkLabel"
      tone="danger"
      :icon="FolderMinus"
      @confirm="confirmUnpark"
    >
      {{ unparkBody }}
    </ConfirmDialog>

    <ConfirmDialog
      v-model:open="unlinkOpen"
      :title="$t('sites.view.removeTitle', { site: unlinkTarget ? siteHost(unlinkTarget, tld) : '' })"
      :confirm-label="$t('sites.view.removeSite')"
      tone="danger"
      :icon="Trash2"
      @confirm="confirmUnlink"
    >
      <i18n-t scope="global" keypath="sites.view.removeBody" tag="span">
        <template #path>
          <span class="font-mono">{{ unlinkTarget ? tildify(unlinkTarget.document_root, home) : "" }}</span>
        </template>
      </i18n-t>
    </ConfirmDialog>

    <!-- create an empty group -->
    <Modal v-model:open="createGroupOpen" :title="$t('sites.view.newGroup')">
      <label class="text-sm font-medium" for="newgroupname">{{ $t("sites.view.groupName") }}</label>
      <Input
        id="newgroupname"
        v-model="createGroupName"
        :placeholder="$t('sites.view.groupPlaceholder')"
        class="mt-2"
        @keyup.enter="createGroupValid && confirmCreateGroup(() => (createGroupOpen = false))"
      />
      <p class="mt-1 text-xs text-muted-foreground">
        {{ $t("sites.view.groupHint") }}
      </p>
      <template #footer="{ close }">
        <Button variant="ghost" @click="close">{{ $t("common.cancel") }}</Button>
        <Button :disabled="!createGroupValid" @click="confirmCreateGroup(close)">
          {{ $t("sites.view.create") }}
        </Button>
      </template>
    </Modal>

    <!-- edit group: rename, or a second step to delete -->
    <Modal
      v-model:open="renameGroupOpen"
      :title="renameGroupConfirmingDelete ? $t('sites.view.deleteGroup') : $t('sites.view.editGroup')"
      @update:open="
        (v: boolean) => {
          if (!v) {
            renameGroupTarget = null;
            renameGroupConfirmingDelete = false;
          }
        }
      "
    >
      <template v-if="!renameGroupConfirmingDelete">
        <label class="text-sm font-medium" for="renamegroupname">{{ $t("sites.view.groupName") }}</label>
        <Input
          id="renamegroupname"
          v-model="renameGroupName"
          :placeholder="$t('sites.view.groupPlaceholder')"
          class="mt-2"
          @keyup.enter="renameGroupValid && confirmRenameGroup(() => (renameGroupOpen = false))"
        />
      </template>
      <p v-else class="text-sm text-muted-foreground">
        <i18n-t scope="global" keypath="sites.view.deleteGroupBody" tag="span">
          <template #group>
            <strong class="text-foreground">{{ renameGroupTarget }}</strong>
          </template>
        </i18n-t>
      </p>
      <template #footer="{ close }">
        <template v-if="!renameGroupConfirmingDelete">
          <Button
            variant="ghost"
            class="mr-auto text-destructive hover:text-destructive"
            @click="renameGroupConfirmingDelete = true"
          >
            {{ $t("sites.view.deleteGroup") }}
          </Button>
          <Button variant="ghost" @click="close">{{ $t("common.cancel") }}</Button>
          <Button :disabled="!renameGroupValid" @click="confirmRenameGroup(close)">
            {{ $t("common.save") }}
          </Button>
        </template>
        <template v-else>
          <Button variant="ghost" @click="renameGroupConfirmingDelete = false">
            {{ $t("common.back") }}
          </Button>
          <Button variant="destructive" @click="confirmDeleteGroup(close)">
            {{ $t("sites.view.deleteGroup") }}
          </Button>
        </template>
      </template>
    </Modal>
  </div>
</template>
