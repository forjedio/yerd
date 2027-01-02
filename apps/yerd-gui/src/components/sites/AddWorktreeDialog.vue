<script setup lang="ts">
import { ArrowLeft, ExternalLink, GitBranch, Loader2 } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import CreateProgress from "@/components/site-create/CreateProgress.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import Select from "@/components/ui/Select.vue";
import { useWorktreeJob } from "@/composables/useWorktreeJob";
import { listSiteProcesses, listWorktrees, openInBrowser } from "@/ipc/client";
import type {
  KeptWorktreeDatabase,
  SiteEntry,
  StatusReport,
  WorktreeAddSpec,
  WorktreeBuild,
  WorktreeDbMode,
} from "@/ipc/types";
import { siteHost, siteUrl } from "@/lib/siteUrl";

/**
 * Adds a git worktree to a Laravel site, or sets one up, and shows the job's
 * progress. With a worktree site in `setup` the form is skipped and the setup
 * starts as soon as the dialog opens, with no options, so the daemon carries on
 * with what was asked for before. There is one worktree job at a time: it keeps
 * running when the dialog closes, and reopening shows it.
 *
 * When a database was kept from an earlier worktree of the typed branch, only
 * the modes that don't conflict with it are offered: the daemon refuses the
 * others with `database_kept`.
 */
const props = defineProps<{
  open: boolean;
  /** The main checkout's site, for an add. */
  site: SiteEntry | null;
  /** The worktree's site, to set it up instead. */
  setup: SiteEntry | null;
  sites: readonly SiteEntry[];
  report: StatusReport | null;
  tld: string;
  /** Refreshes the site list once the job has ended. */
  refresh: () => Promise<void>;
}>();

const emit = defineEmits<{ "update:open": [boolean] }>();

const { t } = useI18n();

/** `package.json` scripts the daemon accepts as a build. */
const BUILD_SCRIPTS = ["build", "prod", "build:prod", "build-prod", "production"];

/** The select's value for "send no mode", which the daemon takes as shared. */
const UNSET = "unset";
type DbChoice = WorktreeDbMode | typeof UNSET;

const job = useWorktreeJob({ isOpen: () => props.open, onFinished: () => props.refresh() });
const { state, phase, log, error, refusal, cancelRequested, inFlight, startedAt, finishedAt, snapshot } =
  job;

const step = ref<"form" | "progress">("form");
const branch = ref("");
const base = ref("");
const db = ref<DbChoice>(UNSET);
const build = ref<WorktreeBuild>("auto");
const formError = ref<string | null>(null);

const kept = ref<KeptWorktreeDatabase[]>([]);
const otherBranches = ref<string[]>([]);
const workers = ref<string[]>([]);
/** The branch whose add the daemon refused because of a kept database. */
const refusedBranch = ref<string | null>(null);
/** Bumped per load so a slow reply for an earlier site is dropped. */
let loadSeq = 0;

/** Loads what the selects offer. A failure leaves the plain choices: the
 *  daemon checks the request either way. */
async function loadChoices(site: string): Promise<void> {
  loadSeq += 1;
  const seq = loadSeq;
  const [worktrees, processes] = await Promise.allSettled([listWorktrees(site), listSiteProcesses()]);
  if (seq !== loadSeq) return;
  if (worktrees.status === "fulfilled") {
    kept.value = worktrees.value.kept_databases ?? [];
    otherBranches.value = worktrees.value.worktrees.map((w) => w.branch).filter((b) => b !== "main");
  }
  if (processes.status === "fulfilled") {
    const own = processes.value.find((entry) => entry.site === site);
    workers.value = own?.processes.map((p) => p.spec.name) ?? [];
  }
}

function resetForm(): void {
  branch.value = "";
  base.value = "";
  db.value = UNSET;
  build.value = "auto";
  formError.value = null;
  refusedBranch.value = null;
  kept.value = [];
  otherBranches.value = [];
  workers.value = [];
}

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    if (inFlight.value) {
      step.value = "progress";
      return;
    }
    job.reset();
    resetForm();
    if (props.setup?.worktree) {
      step.value = "progress";
      const { branch: name, parent } = props.setup.worktree;
      void job.setUp(props.setup.document_root, name, parent);
      return;
    }
    step.value = "form";
    if (props.site) void loadChoices(props.site.name);
  },
  { immediate: true },
);

const branchName = computed(() => branch.value.trim());
const keptDatabase = computed(
  () => kept.value.find((entry) => entry.branch === branchName.value)?.database ?? null,
);
const hasKept = computed(
  () =>
    branchName.value !== "" &&
    (keptDatabase.value !== null || refusedBranch.value === branchName.value),
);

const dbOptions = computed<{ value: DbChoice; label: string }[]>(() => {
  const shared: { value: DbChoice; label: string }[] = [
    { value: UNSET, label: t("sites.worktree.dbDefault") },
    { value: "share", label: t("sites.worktree.dbShare") },
  ];
  if (hasKept.value) {
    return [
      ...shared,
      { value: "reuse", label: t("sites.worktree.dbReuse") },
      { value: "reset", label: t("sites.worktree.dbReset") },
    ];
  }
  return [
    ...shared,
    { value: "auto", label: t("sites.worktree.dbAuto") },
    { value: "empty", label: t("sites.worktree.dbEmpty") },
    { value: "reseed", label: t("sites.worktree.dbReseed") },
    { value: "clone-main", label: t("sites.worktree.dbCloneMain") },
    ...otherBranches.value.map((name) => ({
      value: `clone-${name}` as const,
      label: t("sites.worktree.dbCloneBranch", { branch: name }),
    })),
  ];
});

watch(dbOptions, (options) => {
  if (!options.some((o) => o.value === db.value)) db.value = UNSET;
});

const buildOptions = computed<{ value: WorktreeBuild; label: string }[]>(() => [
  { value: "auto", label: t("sites.worktree.buildAuto") },
  { value: "skip", label: t("sites.worktree.buildSkip") },
  ...BUILD_SCRIPTS.map((name) => ({
    value: `script:${name}` as const,
    label: t("sites.worktree.buildScript", { name }),
  })),
  ...workers.value.map((name) => ({
    value: `worker:${name}` as const,
    label: t("sites.worktree.buildWorker", { name }),
  })),
]);

const canAdd = computed(() => props.site !== null && branchName.value !== "" && !inFlight.value);

/** Adds the worktree. A refusal before any job started comes back to the form,
 *  with the modes for a kept database when that was the reason. */
async function add(): Promise<void> {
  if (!props.site || !canAdd.value) return;
  const spec: WorktreeAddSpec = {
    site: props.site.name,
    branch: branchName.value,
    build: build.value,
  };
  if (base.value.trim() !== "") spec.base = base.value.trim();
  if (db.value !== UNSET) spec.db = db.value;
  formError.value = null;
  step.value = "progress";
  await job.add(spec);
  if (refusal.value === null) return;
  formError.value = error.value;
  if (refusal.value === "database_kept") refusedBranch.value = spec.branch ?? null;
  step.value = "form";
}

/** The worktree's site, once the daemon serves it. A setup is matched by its
 *  folder, since the branch and the parent's name can change meanwhile. */
const served = computed(() => {
  const snap = snapshot.value;
  if (!snap) return null;
  const matches = (s: SiteEntry) =>
    snap.path === undefined
      ? s.worktree?.branch === snap.branch && s.worktree.parent === snap.parent
      : s.document_root === snap.path;
  return props.sites.find(matches) ?? null;
});
const domain = computed(() =>
  served.value ? siteHost(served.value, props.tld) : (snapshot.value?.branch ?? ""),
);
const openUrl = computed(() => (served.value ? siteUrl(served.value, props.report) : ""));

const running = computed(() => step.value === "progress" && state.value === "running");
const stopped = computed(
  () => step.value === "progress" && (state.value === "failed" || state.value === "cancelled"),
);

const title = computed(() => {
  if (step.value === "form") return t("sites.worktree.addTitle", { site: props.site?.name ?? "" });
  return t("sites.worktree.settingUp", { branch: snapshot.value?.branch ?? "" });
});

const doneSummary = computed(() =>
  snapshot.value?.parent
    ? t("sites.worktree.doneSummary", {
        branch: snapshot.value.branch,
        site: snapshot.value.parent,
      })
    : (snapshot.value?.branch ?? ""),
);

function close(): void {
  emit("update:open", false);
}
</script>

<template>
  <DialogFrame :open="open" :title="title" @update:open="emit('update:open', $event)">
    <template v-if="running" #title>
      <Loader2 class="size-4 shrink-0 animate-spin text-brand" aria-hidden="true" />
      <span class="truncate">{{ title }}</span>
    </template>

    <form v-if="step === 'form'" class="space-y-5" data-testid="worktree-form" @submit.prevent="add">
      <InfoBanner v-if="formError" variant="destructive" data-testid="worktree-error">
        {{ formError }}
      </InfoBanner>

      <div>
        <label class="block text-[13px] font-semibold" for="worktree-branch">
          {{ $t("sites.worktree.branch") }}
        </label>
        <Input
          id="worktree-branch"
          v-model="branch"
          class="mt-2 font-mono text-[13px]"
          placeholder="feature/x"
          autofocus
        />
        <p class="mt-1 text-xs text-muted-foreground">{{ $t("sites.worktree.branchHint") }}</p>
      </div>

      <div>
        <label class="block text-[13px] font-semibold" for="worktree-base">
          {{ $t("sites.worktree.base") }}
        </label>
        <Input id="worktree-base" v-model="base" class="mt-2 font-mono text-[13px]" />
        <p class="mt-1 text-xs text-muted-foreground">{{ $t("sites.worktree.baseHint") }}</p>
      </div>

      <div>
        <p class="text-[13px] font-semibold">{{ $t("sites.worktree.database") }}</p>
        <InfoBanner v-if="hasKept" class="mt-2" data-testid="worktree-kept">
          {{
            keptDatabase
              ? $t("sites.worktree.keptNamed", { database: keptDatabase.name })
              : $t("sites.worktree.kept")
          }}
        </InfoBanner>
        <Select
          v-model="db"
          class="mt-2 w-full"
          :options="dbOptions"
          :aria-label="$t('sites.worktree.database')"
          data-testid="worktree-db"
        />
      </div>

      <div>
        <p class="text-[13px] font-semibold">{{ $t("sites.worktree.build") }}</p>
        <Select
          v-model="build"
          class="mt-2 w-full"
          :options="buildOptions"
          :aria-label="$t('sites.worktree.build')"
          data-testid="worktree-build"
        />
      </div>
      <button type="submit" class="hidden" :disabled="!canAdd" />
    </form>

    <CreateProgress
      v-else
      :phases="snapshot?.phases ?? []"
      :phase="phase"
      :state="state"
      :log="log"
      :error="error"
      :domain="domain"
      :open-url="openUrl"
      :secure="served?.secure ?? false"
      :done-summary="doneSummary"
      :started-at="startedAt"
      :finished-at="finishedAt"
    />

    <template #footer-start>
      <template v-if="running">{{ $t("siteCreate.dialog.keepsGoing") }}</template>
      <template v-else-if="stopped && served">{{ $t("sites.worktree.resumeHint") }}</template>
      <Button
        v-else-if="stopped && snapshot?.kind === 'add' && site"
        variant="ghost"
        size="sm"
        @click="step = 'form'"
      >
        <ArrowLeft /> {{ $t("common.back") }}
      </Button>
    </template>

    <template #footer>
      <template v-if="step === 'form'">
        <Button variant="outline" @click="close">{{ $t("common.cancel") }}</Button>
        <Button :disabled="!canAdd" data-testid="worktree-add" @click="add">
          <GitBranch /> {{ $t("sites.worktree.add") }}
        </Button>
      </template>
      <Button v-else-if="running" variant="outline" :disabled="cancelRequested" @click="job.cancel()">
        {{ cancelRequested ? $t("siteCreate.dialog.cancelling") : $t("common.cancel") }}
      </Button>
      <template v-else>
        <Button variant="outline" @click="close">{{ $t("common.close") }}</Button>
        <Button v-if="state === 'succeeded' && openUrl" @click="openInBrowser(openUrl)">
          <ExternalLink /> {{ $t("siteCreate.dialog.openSite") }}
        </Button>
      </template>
    </template>
  </DialogFrame>
</template>
