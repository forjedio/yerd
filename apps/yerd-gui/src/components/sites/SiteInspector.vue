<script setup lang="ts">
import {
  Code2,
  Copy,
  ExternalLink,
  FolderMinus,
  FolderOpen,
  GitBranch,
  Lock,
  LockOpen,
  SquareTerminal,
  Star,
  Trash2,
  Wrench,
  X,
} from "lucide-vue-next";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";

import DesktopAppPickerDialog from "@/components/settings/DesktopAppPickerDialog.vue";
import SiteActionsMenu from "@/components/sites/SiteActionsMenu.vue";
import SiteDomainsCard from "@/components/sites/SiteDomainsCard.vue";
import SiteHeadersCard from "@/components/sites/SiteHeadersCard.vue";
import SiteLaravelAppCard from "@/components/sites/SiteLaravelAppCard.vue";
import SiteProcessesCard from "@/components/sites/SiteProcessesCard.vue";
import SiteEnvironmentCard from "@/components/sites/SiteEnvironmentCard.vue";
import Button from "@/components/ui/Button.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import InspectorFooter from "@/components/ui/InspectorFooter.vue";
import InspectorFrame from "@/components/ui/InspectorFrame.vue";
import { DANGER_TOOL, INSPECTOR_TOOL } from "@/components/ui/styles";
import { loadPlatform, usePlatform } from "@/composables/usePlatform";
import { useSiteEditor } from "@/composables/useSiteEditor";
import { openInBrowser, openPath } from "@/ipc/client";
import type { GroupsState, MigrationTool, SiteEntry, StatusReport } from "@/ipc/types";
import { openTerminalAt } from "@/lib/externalAppChoice";
import {
  canSetUp,
  servedPath,
  servingState,
  tildify,
  urlParts,
  worktreeRemoveCommand,
  worktreeStatus,
} from "@/lib/sites";
import { siteHost, siteUrl } from "@/lib/siteUrl";
import { copyUrlWithToast, toastOnError } from "@/lib/toastActions";
import { cn } from "@/lib/utils";

/**
 * The selected site's inspector: title, status, the action row, the URL, the
 * Environment, Laravel Rust (Laravel Rust sites only), Domains, Headers and
 * Processes cards and the unpark/remove link. In `panel` mode it is a plain column beside the list (wide windows); in
 * `drawer` mode it slides over the window from the right with a backdrop,
 * closing on Escape, the backdrop or its X. Every write goes up as an event;
 * the Sites view owns the mutations. A git worktree also shows its branch and
 * state, with Set up while it needs it, and is removed as a worktree. One Yerd
 * did not create says which git command removes it instead.
 */
const props = defineProps<{
  site: SiteEntry | null;
  mode: "panel" | "drawer";
  /** Drawer mode only: whether the drawer is shown. */
  open?: boolean;
  report: StatusReport | null;
  tld: string;
  home: string | null;
  phpVersions: string[];
  defaultPhp: string;
  groups: GroupsState;
  /** The site's current group, or "" when ungrouped. */
  currentGroup: string;
  busy?: boolean;
  /** Whether a "share publicly" action for this site is in flight. */
  sharing?: boolean;
  /** The parked root serving this site, or null for a linked/unmatched one. */
  parentDir: string | null;
  /** The tools with settings for this site, when it has no `.yerd.toml`. */
  importTools?: MigrationTool[];
}>();

const emit = defineEmits<{
  close: [];
  changePhp: [site: SiteEntry, version: string];
  clearPhp: [site: SiteEntry];
  changeWebRoot: [site: SiteEntry, path: string];
  toggleSecure: [site: SiteEntry];
  toggleFrontController: [site: SiteEntry, enabled: boolean];
  changeGroup: [site: SiteEntry, group: string];
  changeWpAutoLogin: [site: SiteEntry, enabled: boolean, user: string | null];
  share: [site: SiteEntry];
  unlink: [site: SiteEntry];
  applyProjectFile: [site: SiteEntry];
  exportProjectFile: [site: SiteEntry];
  importSettings: [site: SiteEntry];
  addWorktree: [site: SiteEntry];
  setUpWorktree: [site: SiteEntry];
  removeWorktree: [site: SiteEntry];
  domainsChanged: [];
  toggleFavourite: [site: SiteEntry];
  createGroupAndMove: [site: SiteEntry, name: string];
  unpark: [dir: string];
  nodeChanged: [];
}>();

const { t } = useI18n();
const { supportsPathInstall, isMac, isLinux } = usePlatform();

const drawer = computed(() => props.mode === "drawer");
const shown = computed(() => (drawer.value ? !!props.open : true) && props.site !== null);
const shownSite = computed(() => (shown.value ? props.site : null));

const editor = useSiteEditor(() => shownSite.value);

const layerOpen = ref(false);

const processesCard = ref<InstanceType<typeof SiteProcessesCard> | null>(null);

function refreshProcesses(): void {
  void processesCard.value?.refresh();
}

const laravelAppCard = ref<InstanceType<typeof SiteLaravelAppCard> | null>(null);

function refreshLaravelApp(): void {
  void laravelAppCard.value?.refresh();
}

function isLayerOpen(): boolean {
  return layerOpen.value;
}

const url = computed(() => (props.site ? siteUrl(props.site, props.report) : ""));
const urlSplit = computed(() => urlParts(url.value));
const worktreeState = computed(() =>
  props.site?.worktree ? worktreeStatus(props.site.worktree.state) : null,
);
/** Whether removing the worktree is the only way offered to take the site away:
 *  unlinking one Yerd created would leave its folder behind. */
const removedAsWorktree = computed(() => props.site?.worktree?.created_by_yerd === true);
const status = computed(() => (props.site ? servingState(props.site, props.report) : null));

function openSite(site: SiteEntry): void {
  void toastOnError(t("sites.inspector.openSiteFailed"), () => openInBrowser(siteUrl(site, props.report)));
}

function openTerminal(site: SiteEntry): void {
  void openTerminalAt(site.document_root, t("sites.inspector.openTerminalFailed"));
}

function reveal(site: SiteEntry): void {
  void toastOnError(t("sites.inspector.revealFailed"), () => openPath(site.document_root));
}

async function copyUrl(): Promise<void> {
  await copyUrlWithToast(url.value);
}

function changeIde(value: string): void {
  if (props.site) void editor.changeIde(props.site, value);
}

/** The site the Linux app picker was opened for, captured at open so a pick
 *  made after the inspector moved on still lands on that site. */
const idePickerSite = ref<string | null>(null);

/** "Choose another app…": the bundle dialog on macOS, the application list on
 *  Linux. */
function chooseIde(): void {
  if (!props.site) return;
  if (isMac.value) void editor.chooseBundle(props.site);
  else if (isLinux.value) idePickerSite.value = props.site.name;
}

function onIdePickerOpen(open: boolean): void {
  if (!open) idePickerSite.value = null;
}

onMounted(() => {
  void loadPlatform();
});

</script>

<template>
  <InspectorFrame
    :mode="mode"
    :shown="shown && site !== null"
    :label="$t('sites.inspector.label')"
    testid="site-inspector"
    backdrop-class="site-inspector-backdrop"
    :layer-open="isLayerOpen"
    @close="emit('close')"
  >
    <template v-if="site">
      <div class="flex flex-1 flex-col px-7 pb-6 pt-7">
        <div class="flex items-start gap-3">
          <div class="min-w-0 flex-1">
            <h2 class="truncate font-mono text-[22px] font-semibold leading-tight tracking-[-0.2px]">
              {{ siteHost(site, tld) }}
            </h2>
            <button
              type="button"
              class="mt-1.5 flex max-w-full items-center gap-1.5 text-faint hover:text-foreground"
              :title="$t('sites.inspector.reveal', { path: site.document_root })"
              data-testid="inspector-path"
              @click="reveal(site)"
            >
              <FolderOpen class="size-3 shrink-0" aria-hidden="true" />
              <span class="truncate font-mono text-xs text-muted-foreground">
                {{ tildify(servedPath(site), home) }}
              </span>
            </button>
          </div>
          <span
            v-if="status"
            data-testid="serving-pill"
            :class="
              cn(
                'mt-1.5 inline-flex shrink-0 items-center gap-1.5 text-xs font-semibold',
                status.tone === 'ok' && 'text-success',
                status.tone === 'warn' && 'text-warning',
                status.tone === 'bad' && 'text-destructive',
              )
            "
          >
            <span class="size-1.5 rounded-full bg-current" aria-hidden="true" />
            {{ status.label }}
          </span>
          <Button
            v-if="drawer"
            variant="outline"
            size="icon"
            class="size-8 shrink-0"
            :aria-label="$t('sites.inspector.close')"
            @click="emit('close')"
          >
            <X />
          </Button>
        </div>

        <div class="mt-5 flex flex-wrap items-center gap-2">
          <Button :class="INSPECTOR_TOOL" @click="openSite(site)">
            <ExternalLink /> {{ $t("sites.inspector.openSite") }}
          </Button>
          <Button
            variant="outline"
            size="icon"
            :class="
              cn(
                'size-[34px]',
                site.favourite && 'border-warning/60 bg-warning/15 text-warning hover:bg-warning/20 hover:text-warning',
              )
            "
            :aria-pressed="site.favourite === true"
            :aria-label="site.favourite ? $t('sites.inspector.unstar', { name: site.name }) : $t('sites.inspector.star', { name: site.name })"
            :title="site.favourite ? $t('sites.inspector.removeFavourite') : $t('sites.inspector.addFavourite')"
            @click="emit('toggleFavourite', site)"
          >
            <Star :class="site.favourite ? 'fill-current' : ''" />
          </Button>
          <Button
            v-if="supportsPathInstall"
            variant="outline"
            :class="INSPECTOR_TOOL"
            :title="editor.editorTooltip.value"
            @click="editor.openEditor(site)"
          >
            <Code2 /> {{ $t("sites.inspector.editor") }}
          </Button>
          <Button variant="outline" :class="INSPECTOR_TOOL" @click="openTerminal(site)">
            <SquareTerminal /> {{ $t("sites.inspector.terminal") }}
          </Button>
          <Button variant="outline" :class="INSPECTOR_TOOL" @click="reveal(site)">
            <FolderOpen /> {{ isMac ? "Finder" : $t("sites.inspector.files") }}
          </Button>
          <SiteActionsMenu
            v-model:layer-open="layerOpen"
            :site="site"
            :report="report"
            :tld="tld"
            :home="home"
            :groups="groups"
            :current-group="currentGroup"
            :parent-dir="parentDir"
            :sharing="sharing"
            :busy="busy"
            :editor-available="supportsPathInstall"
            :ide-options="editor.ideOptions.value"
            :selected-ide="editor.selectedIde.value"
            :import-tools="importTools"
            @share="(s) => emit('share', s)"
            @change-web-root="(s, path) => emit('changeWebRoot', s, path)"
            @toggle-front-controller="(s, on) => emit('toggleFrontController', s, on)"
            @change-group="(s, g) => emit('changeGroup', s, g)"
            @create-group-and-move="(s, name) => emit('createGroupAndMove', s, name)"
            @unpark="(dir) => emit('unpark', dir)"
            @unlink="(s) => emit('unlink', s)"
            @apply-project-file="(s) => emit('applyProjectFile', s)"
            @export-project-file="(s) => emit('exportProjectFile', s)"
            @import-settings="(s) => emit('importSettings', s)"
            @add-worktree="(s) => emit('addWorktree', s)"
            @set-up-worktree="(s) => emit('setUpWorktree', s)"
            @remove-worktree="(s) => emit('removeWorktree', s)"
            @change-ide="changeIde"
            @choose-ide="chooseIde"
          />
          <DesktopAppPickerDialog
            v-if="idePickerSite !== null"
            :open="idePickerSite !== null"
            kind="editor"
            :site="idePickerSite"
            @update:open="onIdePickerOpen"
            @chosen="editor.reload()"
          />
        </div>

        <div
          class="mt-4 flex h-10 items-center gap-2.5 rounded-lg border bg-background px-3.5"
          data-testid="inspector-url"
        >
          <Lock v-if="site.secure" class="size-3.5 shrink-0 text-success" :aria-label="$t('sites.inspector.secured')" />
          <LockOpen v-else class="size-3.5 shrink-0 text-faint" :aria-label="$t('sites.inspector.notSecured')" />
          <span class="min-w-0 flex-1 truncate font-mono text-[13px]">
            {{ urlSplit.text }}<span v-if="urlSplit.port" class="text-warning">:{{ urlSplit.port }}</span>{{ urlSplit.path }}
          </span>
          <button
            type="button"
            class="shrink-0 rounded p-1 text-faint transition-colors hover:text-foreground"
            :aria-label="$t('sites.inspector.copyUrl')"
            :title="$t('sites.inspector.copyUrl')"
            @click="copyUrl"
          >
            <Copy class="size-3.5" />
          </button>
        </div>

        <div
          v-if="site.worktree && worktreeState"
          class="mt-4 rounded-[10px] border bg-card px-4 py-3"
          data-testid="inspector-worktree"
        >
          <div class="flex items-center gap-3">
            <GitBranch class="size-4 shrink-0 text-faint" aria-hidden="true" />
            <div class="min-w-0 flex-1">
              <p class="truncate font-mono text-[13px] font-semibold">{{ site.worktree.branch }}</p>
              <p class="truncate text-xs text-muted-foreground">
                {{
                  site.worktree.parent
                    ? $t("sites.worktree.of", { site: site.worktree.parent })
                    : $t("sites.worktree.ofNone")
                }}<template v-if="site.worktree.database">
                  · {{ $t("sites.worktree.ownDatabase", { database: site.worktree.database.name }) }}</template>
              </p>
            </div>
            <span
              :class="
                cn(
                  'shrink-0 text-xs font-semibold',
                  worktreeState.tone === 'ok' && 'text-success',
                  worktreeState.tone === 'busy' && 'text-brand',
                  worktreeState.tone === 'warn' && 'text-warning',
                  worktreeState.tone === 'bad' && 'text-destructive',
                )
              "
            >
              {{ worktreeState.label }}
            </span>
            <Button
              v-if="canSetUp(site)"
              size="sm"
              data-testid="inspector-worktree-setup"
              @click="emit('setUpWorktree', site)"
            >
              <Wrench /> {{ $t("sites.worktree.setUp") }}
            </Button>
          </div>
          <InfoBanner
            v-if="!site.worktree.created_by_yerd"
            class="mt-3"
            data-testid="inspector-worktree-foreign"
          >
            <i18n-t scope="global" keypath="sites.worktree.notCreated" tag="span">
              <template #command>
                <code class="select-text font-mono text-foreground [overflow-wrap:anywhere]">{{
                  worktreeRemoveCommand(site.document_root)
                }}</code>
              </template>
            </i18n-t>
          </InfoBanner>
        </div>

        <div class="mt-7 space-y-7">
          <SiteEnvironmentCard
            :site="site"
            :report="report"
            :php-versions="phpVersions"
            :default-php="defaultPhp"
            :home="home"
            :parent-dir="parentDir"
            :busy="busy"
            @change-php="(s, v) => emit('changePhp', s, v)"
            @clear-php="(s) => emit('clearPhp', s)"
            @toggle-secure="(s) => emit('toggleSecure', s)"
            @change-wp-auto-login="(s, on, user) => emit('changeWpAutoLogin', s, on, user)"
            @node-changed="emit('nodeChanged')"
          />
          <SiteLaravelAppCard
            v-if="site.framework === 'laravel_rust' || site.framework === 'laravel_go'"
            ref="laravelAppCard"
            :site="site"
            :framework="site.framework"
            @processes-changed="refreshProcesses"
          />
          <SiteDomainsCard :site="site" :tld="tld" @domains-changed="emit('domainsChanged')" />
          <SiteHeadersCard :site="site" />
          <SiteProcessesCard ref="processesCard" :site="site" @processes-changed="refreshLaravelApp" />
        </div>

        <InspectorFooter
          v-if="site.worktree || (site.kind === 'parked' && parentDir) || site.kind === 'linked'"
        >
          <Button
            v-if="site.worktree"
            variant="outline"
            :class="DANGER_TOOL"
            :disabled="busy || !site.worktree.created_by_yerd"
            data-testid="inspector-remove-worktree"
            @click="emit('removeWorktree', site)"
          >
            <Trash2 /> {{ $t("sites.worktree.removeItem") }}
          </Button>
          <Button
            v-if="!removedAsWorktree && site.kind === 'parked' && parentDir"
            variant="outline"
            :class="DANGER_TOOL"
            data-testid="inspector-footer-action"
            :title="$t('sites.inspector.unparkTitle', { dir: tildify(parentDir, home) })"
            @click="emit('unpark', parentDir)"
          >
            <FolderMinus /> {{ $t("sites.inspector.unpark") }}
          </Button>
          <Button
            v-else-if="!removedAsWorktree && site.kind === 'linked'"
            variant="outline"
            :class="DANGER_TOOL"
            :disabled="busy"
            data-testid="inspector-footer-action"
            @click="emit('unlink', site)"
          >
            <Trash2 /> {{ $t("sites.inspector.remove") }}
          </Button>
        </InspectorFooter>
      </div>
    </template>
  </InspectorFrame>
</template>

