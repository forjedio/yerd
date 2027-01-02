<script setup lang="ts">
import {
  Check,
  Code2,
  Copy,
  Ellipsis,
  FileCog,
  FileDown,
  FileInput,
  FolderMinus,
  FolderTree,
  Gauge,
  GitBranch,
  Layers,
  Plus,
  Route,
  ScrollText,
  Share2,
  SquareTerminal,
  Trash2,
  UserRound,
  Wifi,
  Wrench,
} from "lucide-vue-next";
import { PopoverAnchor, PopoverContent, PopoverPortal, PopoverRoot } from "reka-ui";
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { useRouter } from "vue-router";

import LogTailDialog from "@/components/LogTailDialog.vue";
import SiteRoutesPanel from "@/components/SiteRoutesPanel.vue";
import TinkerDialog from "@/components/sites/TinkerDialog.vue";
import WebRootDialog from "@/components/sites/WebRootDialog.vue";
import Button from "@/components/ui/Button.vue";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuSub,
  DropdownMenuSubContent,
  DropdownMenuSubTrigger,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import Input from "@/components/ui/Input.vue";
import Modal from "@/components/ui/Modal.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import LanSiteCard from "@/components/lan/LanSiteCard.vue";
import { rememberInsightsSite } from "@/composables/useInsights";
import { useToast } from "@/composables/useToast";
import { t } from "@/i18n";
import { closeSiteOnLan, openInBrowser, openSiteOnLan, phpLogs } from "@/ipc/client";
import type { GroupsState, LanSite, MigrationTool, SiteEntry, StatusReport } from "@/ipc/types";
import { toolsLabel } from "@/lib/migration";
import { formatChord } from "@/lib/shortcuts/format";
import { isMac } from "@/lib/shortcuts/platform";
import {
  canAddWorktree,
  canSetUp,
  groupNameAvailable,
  isAppSite,
  tildify,
} from "@/lib/sites";
import { siteHost, siteUrl } from "@/lib/siteUrl";
import { copyUrlWithToast, toastOnError } from "@/lib/toastActions";
import { openWpAdmin } from "@/lib/wpAdmin";

/**
 * The inspector's `···` menu. It holds the actions the draft draws (Copy URL,
 * Share publicly, Change web root, Move to group with its New group popover,
 * Routing rules, Unpark or Remove) plus those the old details sidebar had and
 * the draft does not (the Editor override, WP Admin or Insights), and Open on
 * LAN, whose dialog shows the site's LAN URL and QR code. Import settings
 * shows only when another tool has settings for the site. A Laravel site offers
 * Add worktree; a worktree offers Set up while it needs it, and Remove worktree,
 * which is disabled for one Yerd did not create (the inspector says why).
 * Dialogs opened from here open on the next tick so the menu's focus restore
 * doesn't fight them.
 *
 * `layerOpen` is true while the dropdown or the New group popover is open, so
 * the drawer can leave Escape to that layer: reka never prevents Escape and
 * listens on `window`, after the drawer's document listener. It is cleared on
 * unmount too, since a menu torn down while open never reports closing.
 */
const props = defineProps<{
  site: SiteEntry;
  report: StatusReport | null;
  tld: string;
  home: string | null;
  groups: GroupsState;
  /** The site's current group, or "" when ungrouped. */
  currentGroup: string;
  /** The parked root serving this site, or null for a linked/unmatched one. */
  parentDir: string | null;
  sharing?: boolean;
  busy?: boolean;
  /** Whether the host can launch editors (macOS and Linux). */
  editorAvailable: boolean;
  ideOptions: { value: string; label: string }[];
  selectedIde: string;
  /** The tools with settings for this site, when it has no `.yerd.toml`. */
  importTools?: MigrationTool[];
}>();

const emit = defineEmits<{
  share: [site: SiteEntry];
  changeWebRoot: [site: SiteEntry, path: string];
  toggleFrontController: [site: SiteEntry, enabled: boolean];
  changeGroup: [site: SiteEntry, group: string];
  createGroupAndMove: [site: SiteEntry, name: string];
  unpark: [dir: string];
  unlink: [site: SiteEntry];
  applyProjectFile: [site: SiteEntry];
  exportProjectFile: [site: SiteEntry];
  importSettings: [site: SiteEntry];
  addWorktree: [site: SiteEntry];
  setUpWorktree: [site: SiteEntry];
  removeWorktree: [site: SiteEntry];
  changeIde: [value: string];
  chooseIde: [];
}>();

const layerOpen = defineModel<boolean>("layerOpen", { default: false });

const router = useRouter();

const copyHint = formatChord({ mod: true, key: "c" }, isMac());

const host = computed(() => siteHost(props.site, props.tld));
const menuOpen = ref(false);
const newGroupOpen = ref(false);
const newGroupName = ref("");
const webRootOpen = ref(false);
const routingOpen = ref(false);
const phpLogOpen = ref(false);
const tinkerOpen = ref(false);

function fetchPhpLog(lines: number): Promise<string[]> {
  return phpLogs(props.site.php, lines);
}

watch([menuOpen, newGroupOpen], ([menu, popover]) => {
  layerOpen.value = menu || popover;
});

onBeforeUnmount(() => {
  layerOpen.value = false;
});

/** Set when New group… is picked: the closing menu must then skip its focus
 *  restore, or refocusing the `···` trigger counts as a focus-outside for the
 *  non-modal popover and dismisses it as soon as it opens. */
let keepFocusOnClose = false;

function onMenuCloseAutoFocus(event: Event): void {
  if (!keepFocusOnClose) return;
  keepFocusOnClose = false;
  event.preventDefault();
}

const newGroupValid = computed(() => groupNameAvailable(newGroupName.value, props.groups.order));

function later(open: () => void): void {
  void nextTick(open);
}

function openNewGroup(): void {
  keepFocusOnClose = true;
  newGroupName.value = "";
  later(() => {
    newGroupOpen.value = true;
  });
}

function submitNewGroup(): void {
  if (!newGroupValid.value) return;
  emit("createGroupAndMove", props.site, newGroupName.value.trim());
  newGroupOpen.value = false;
}

function moveTo(group: string): void {
  if (group !== props.currentGroup) emit("changeGroup", props.site, group);
}

async function copyUrl(): Promise<void> {
  await copyUrlWithToast(siteUrl(props.site, props.report));
}

function openInsights(): void {
  rememberInsightsSite(props.site.name);
  void router.push("/insights");
}

const lanOpen = ref(false);
const lanSite = ref<LanSite | null>(null);
const lanError = ref<string | null>(null);
const lanClosing = ref(false);

/** Open the site on its LAN port (a no-op that keeps the port when it is open
 *  already) and show its URL, QR code and warnings. */
async function openLan(): Promise<void> {
  lanSite.value = null;
  lanError.value = null;
  lanOpen.value = true;
  try {
    lanSite.value = await openSiteOnLan(props.site.name);
  } catch (e) {
    lanError.value = e instanceof Error ? e.message : String(e);
  }
}

async function closeLan(name: string): Promise<void> {
  lanClosing.value = true;
  const ok = await toastOnError(t("lan.closeFailed", { site: name }), () => closeSiteOnLan(name));
  lanClosing.value = false;
  if (ok) {
    lanOpen.value = false;
    useToast().success(t("lan.closed", { site: name }));
  }
}
</script>

<template>
  <PopoverRoot v-model:open="newGroupOpen">
    <PopoverAnchor class="inline-flex">
      <DropdownMenu v-model:open="menuOpen">
        <DropdownMenuTrigger as-child>
          <Button
            variant="outline"
            size="icon"
            class="size-[34px]"
            :aria-label="$t('sites.actions.moreLabel', { site: site.name })"
          >
            <Ellipsis />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="w-60" @close-auto-focus="onMenuCloseAutoFocus">
          <DropdownMenuItem @select="copyUrl">
            <Copy class="size-4" /> {{ $t("sites.actions.copyUrl") }}
            <span class="ml-auto text-[11px] text-faint">{{ copyHint }}</span>
          </DropdownMenuItem>
          <DropdownMenuItem :disabled="sharing" @select="emit('share', site)">
            <Spinner v-if="sharing" class="size-4" />
            <Share2 v-else class="size-4" />
            {{ $t("sites.actions.share") }}
          </DropdownMenuItem>
          <DropdownMenuItem data-testid="lan-item" @select="later(openLan)">
            <Wifi class="size-4" /> {{ $t("sites.actions.openOnLan") }}
          </DropdownMenuItem>
          <DropdownMenuSeparator />
          <DropdownMenuItem
            v-if="!site.is_wordpress && !isAppSite(site)"
            @select="later(() => (webRootOpen = true))"
          >
            <FolderTree class="size-4" /> {{ $t("sites.actions.webRoot") }}
          </DropdownMenuItem>
          <DropdownMenuSub>
            <DropdownMenuSubTrigger>
              <Layers class="size-4" /> {{ $t("sites.actions.moveToGroup") }}
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent class="w-52">
              <DropdownMenuItem data-group="" @select="moveTo('')">
                <Check :class="currentGroup === '' ? 'size-4' : 'size-4 opacity-0'" />
                {{ $t("sites.actions.noGroup") }}
              </DropdownMenuItem>
              <DropdownMenuItem
                v-for="g in groups.order"
                :key="g"
                :data-group="g"
                @select="moveTo(g)"
              >
                <Check :class="currentGroup === g ? 'size-4' : 'size-4 opacity-0'" />
                <span class="truncate">{{ g }}</span>
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem @select="openNewGroup">
                <Plus class="size-4" /> {{ $t("sites.actions.newGroup") }}
              </DropdownMenuItem>
            </DropdownMenuSubContent>
          </DropdownMenuSub>
          <DropdownMenuItem
            v-if="!isAppSite(site)"
            @select="later(() => (routingOpen = true))"
          >
            <Route class="size-4" /> {{ $t("sites.actions.routing") }}
          </DropdownMenuItem>
          <DropdownMenuItem
            v-if="!isAppSite(site)"
            data-testid="php-log-item"
            @select="later(() => (phpLogOpen = true))"
          >
            <ScrollText class="size-4" /> {{ $t("sites.actions.phpLog") }}
          </DropdownMenuItem>
          <DropdownMenuItem
            v-if="site.is_laravel"
            data-testid="tinker-item"
            @select="later(() => (tinkerOpen = true))"
          >
            <SquareTerminal class="size-4" /> {{ $t("sites.actions.tinker") }}
          </DropdownMenuItem>
          <DropdownMenuItem
            v-if="canAddWorktree(site)"
            data-testid="add-worktree-item"
            @select="later(() => emit('addWorktree', site))"
          >
            <GitBranch class="size-4" /> {{ $t("sites.worktree.addItem") }}
          </DropdownMenuItem>
          <DropdownMenuItem
            v-if="canSetUp(site)"
            data-testid="setup-worktree-item"
            @select="later(() => emit('setUpWorktree', site))"
          >
            <Wrench class="size-4" /> {{ $t("sites.worktree.setUp") }}
          </DropdownMenuItem>
          <DropdownMenuItem @select="emit('applyProjectFile', site)">
            <FileCog class="size-4" /> {{ $t("sites.actions.applyProject") }}
          </DropdownMenuItem>
          <DropdownMenuItem @select="emit('exportProjectFile', site)">
            <FileDown class="size-4" /> {{ $t("sites.actions.exportProject") }}
          </DropdownMenuItem>
          <DropdownMenuItem
            v-if="importTools?.length"
            data-testid="import-settings-item"
            @select="later(() => emit('importSettings', site))"
          >
            <FileInput class="size-4" />
            {{ $t("sites.migration.menuItem", { tool: toolsLabel(importTools) }) }}
          </DropdownMenuItem>
          <DropdownMenuSub v-if="editorAvailable">
            <DropdownMenuSubTrigger>
              <Code2 class="size-4" /> {{ $t("sites.actions.editor") }}
            </DropdownMenuSubTrigger>
            <DropdownMenuSubContent class="w-56">
              <DropdownMenuItem
                v-for="o in ideOptions"
                :key="o.value"
                :data-ide="o.value"
                @select="emit('changeIde', o.value)"
              >
                <Check :class="selectedIde === o.value ? 'size-4' : 'size-4 opacity-0'" />
                <span class="truncate">{{ o.label }}</span>
              </DropdownMenuItem>
              <DropdownMenuSeparator />
              <DropdownMenuItem data-testid="choose-ide" @select="later(() => emit('chooseIde'))">
                <span class="size-4" aria-hidden="true" />
                <span class="truncate">{{ $t("sites.editor.chooseApp") }}</span>
              </DropdownMenuItem>
            </DropdownMenuSubContent>
          </DropdownMenuSub>
          <DropdownMenuItem v-if="site.is_wordpress" @select="openWpAdmin(site, report)">
            <UserRound class="size-4" /> WP Admin
          </DropdownMenuItem>
          <DropdownMenuItem v-else @select="openInsights">
            <Gauge class="size-4" /> Insights
          </DropdownMenuItem>
          <template v-if="site.worktree">
            <DropdownMenuSeparator />
            <DropdownMenuItem
              class="text-destructive focus:text-destructive"
              :disabled="!site.worktree.created_by_yerd"
              data-testid="remove-worktree-item"
              @select="later(() => emit('removeWorktree', site))"
            >
              <Trash2 class="size-4" /> {{ $t("sites.worktree.removeItem") }}
            </DropdownMenuItem>
          </template>
          <template
            v-if="
              !site.worktree?.created_by_yerd &&
              ((site.kind === 'parked' && parentDir) || site.kind === 'linked')
            "
          >
            <DropdownMenuSeparator />
            <DropdownMenuItem
              v-if="site.kind === 'parked' && parentDir"
              class="text-destructive focus:text-destructive"
              @select="emit('unpark', parentDir)"
            >
              <FolderMinus class="size-4" />
              {{ $t("sites.actions.unpark", { folder: tildify(parentDir, home) }) }}
            </DropdownMenuItem>
            <DropdownMenuItem
              v-else
              class="text-destructive focus:text-destructive"
              @select="emit('unlink', site)"
            >
              <Trash2 class="size-4" /> {{ $t("sites.actions.remove") }}
            </DropdownMenuItem>
          </template>
        </DropdownMenuContent>
      </DropdownMenu>
    </PopoverAnchor>

    <PopoverPortal>
      <PopoverContent
        align="end"
        :side-offset="6"
        class="z-[60] w-[248px] rounded-[10px] border bg-popover p-3.5 text-popover-foreground shadow-md focus:outline-none"
      >
        <form v-if="newGroupOpen" data-testid="new-group-popover" @submit.prevent="submitNewGroup">
          <p class="text-[13px] font-semibold">{{ $t("sites.view.newGroup") }}</p>
          <Input
            v-model="newGroupName"
            class="mt-2.5"
            :placeholder="$t('sites.view.groupPlaceholder')"
            :aria-label="$t('sites.actions.newGroupName')"
            autofocus
          />
          <p class="mt-2 text-[11px] text-faint">{{ $t("sites.actions.groupHint") }}</p>
          <div class="mt-3 flex justify-end gap-2">
            <Button variant="ghost" size="sm" @click="newGroupOpen = false">{{ $t("common.cancel") }}</Button>
            <Button size="sm" type="submit" :disabled="!newGroupValid">
              {{ $t("sites.actions.createAndMove") }}
            </Button>
          </div>
        </form>
      </PopoverContent>
    </PopoverPortal>
  </PopoverRoot>

  <WebRootDialog
    v-model:open="webRootOpen"
    :site="site"
    :busy="busy"
    @change-web-root="(s, path) => emit('changeWebRoot', s, path)"
  />

  <Modal v-model:open="routingOpen" :title="$t('sites.actions.routingTitle', { host })" size="lg">
    <template
      v-if="!site.is_wordpress && !isAppSite(site) && site.uses_front_controller !== undefined"
    >
      <div class="rounded-lg border px-3 py-3">
        <div class="flex items-center justify-between gap-4">
          <div>
            <p class="text-sm font-medium">{{ $t("sites.actions.frontController") }}</p>
            <p class="mt-1 text-xs text-muted-foreground">
              <i18n-t scope="global" keypath="sites.actions.frontControllerHint" tag="span">
                <template #index><code class="font-mono">index.php</code></template>
                <template #php><code class="font-mono">.php</code></template>
              </i18n-t>
            </p>
          </div>
          <Switch
            :model-value="site.uses_front_controller"
            :disabled="busy"
            :aria-label="$t('sites.actions.frontController')"
            @update:model-value="emit('toggleFrontController', site, $event)"
          />
        </div>
      </div>
      <hr class="my-4" />
    </template>
    <SiteRoutesPanel :site="site" />
  </Modal>

  <Modal v-model:open="lanOpen" :title="$t('sites.actions.lanTitle', { site: site.name })" size="lg">
    <div v-if="lanSite" data-testid="lan-dialog">
      <LanSiteCard
        :site="lanSite"
        :closing="lanClosing"
        @copy="copyUrlWithToast"
        @open="openInBrowser"
        @close="closeLan"
      />
      <p class="mt-3 text-xs text-faint">{{ $t("sites.actions.lanHint") }}</p>
    </div>
    <p v-else-if="lanError" class="text-[13px] text-destructive" data-testid="lan-error">{{ lanError }}</p>
    <div v-else class="flex justify-center py-8"><Spinner class="size-5" /></div>
  </Modal>

  <LogTailDialog
    v-model:open="phpLogOpen"
    :title="$t('sites.actions.phpLogTitle', { version: site.php })"
    :source="site.php"
    :fetch="fetchPhpLog"
    testid="php-log"
  />

  <TinkerDialog v-if="site.is_laravel" v-model:open="tinkerOpen" :site="site.name" />

</template>
