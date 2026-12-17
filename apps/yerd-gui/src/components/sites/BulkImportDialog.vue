<script setup lang="ts">
import { ChevronDown, FileInput } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import MigrationPreview from "@/components/sites/MigrationPreview.vue";
import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { usePlatform } from "@/composables/usePlatform";
import { migrationPlan } from "@/ipc/client";
import type { MigrationPlan, MigrationPlanSite, MigrationTool } from "@/ipc/types";
import { BULK_TOOLS, toolLabel } from "@/lib/migration";
import { kindLabel, modeLabel } from "@/lib/siteProcesses";
import { tildify } from "@/lib/sites";

/**
 * "Import from…": a dry run of a bulk import from Herd or Valet (macOS only),
 * Lerd or Flock, read from the daemon's `migration_plan`. It lists the folders to
 * park, every site with what happens to it, and the proxies. Sites that
 * declare processes are listed with one switch, off by default; turning it on
 * sends each site's digest so those processes are imported. Import emits the
 * tool and that trust map; the Sites view runs and tracks the job.
 */
const props = defineProps<{
  open: boolean;
  home: string | null;
  /** The tool to open on, e.g. from the park toast; null for the first one. */
  initialTool: MigrationTool | null;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  import: [tool: MigrationTool, trustProcesses: Record<string, string>];
}>();

const { t } = useI18n();
const { isMac } = usePlatform();

const tools = computed(() => BULK_TOOLS.filter((x) => isMac.value || (x !== "herd" && x !== "valet")));
const toolOptions = computed(() => tools.value.map((x) => ({ value: x, label: toolLabel(x) })));

const tool = ref<MigrationTool>("lerd");
const plan = ref<MigrationPlan | null>(null);
const error = ref<string | null>(null);
const loading = ref(false);
const allowProcesses = ref(false);
const expanded = ref<Set<string>>(new Set());
let seq = 0;

const withProcesses = computed(() =>
  (plan.value?.sites ?? []).filter(
    (s) => !s.conflict && !s.project_file_exists && (s.processes?.length ?? 0) > 0 && s.processes_digest,
  ),
);

const hasWork = computed(() => {
  const p = plan.value;
  if (!p) return false;
  return (
    p.parked.some((d) => !d.already_parked) ||
    p.sites.some((s) => !s.conflict) ||
    p.proxies.some((x) => !x.conflict)
  );
});

const canImport = computed(() => !loading.value && plan.value?.source_found === true && hasWork.value);

async function load(): Promise<void> {
  seq += 1;
  const mine = seq;
  loading.value = true;
  error.value = null;
  plan.value = null;
  allowProcesses.value = false;
  expanded.value = new Set();
  try {
    const reply = await migrationPlan(tool.value);
    if (mine === seq) plan.value = reply;
  } catch (e) {
    if (mine === seq) error.value = e instanceof Error ? e.message : String(e);
  } finally {
    if (mine === seq) loading.value = false;
  }
}

function pickTool(value: string): void {
  const next = tools.value.find((x) => x === value);
  if (!next || next === tool.value) return;
  tool.value = next;
  void load();
}

watch(
  () => props.open,
  (open) => {
    seq += 1;
    if (!open) return;
    const wanted = props.initialTool;
    tool.value = wanted && tools.value.includes(wanted) ? wanted : (tools.value[0] ?? "lerd");
    void load();
  },
  { immediate: true },
);

function toggle(path: string): void {
  const next = new Set(expanded.value);
  if (next.has(path)) next.delete(path);
  else next.add(path);
  expanded.value = next;
}

function actionText(s: MigrationPlanSite): string {
  if (s.conflict) return s.conflict;
  if (s.action === "link") return t("sites.migration.bulk.actionLink");
  if (s.action === "already_site") return t("sites.migration.bulk.actionAlready");
  return t("sites.migration.bulk.actionParked");
}

function notesCount(s: MigrationPlanSite): number {
  return s.unmapped?.length ?? 0;
}

function hasDetails(s: MigrationPlanSite): boolean {
  return !s.conflict && (s.contents !== undefined || notesCount(s) > 0);
}

function trustMap(): Record<string, string> {
  if (!allowProcesses.value) return {};
  return Object.fromEntries(withProcesses.value.map((s) => [s.path, s.processes_digest ?? ""]));
}

function accept(): void {
  if (!canImport.value) return;
  emit("import", tool.value, trustMap());
  emit("update:open", false);
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('sites.migration.bulk.title')"
    width="xl"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex flex-wrap items-center gap-3">
      <span class="text-[13px] font-semibold">{{ $t("sites.migration.importFrom") }}</span>
      <SegmentedControl
        :model-value="tool"
        :options="toolOptions"
        :aria-label="$t('sites.migration.importFrom')"
        data-testid="bulk-tool-picker"
        @update:model-value="pickTool"
      />
    </div>
    <i18n-t scope="global" keypath="sites.migration.bulk.intro" tag="p" class="mt-3 text-[13px] text-muted-foreground">
      <template #file><code class="font-mono">.yerd.toml</code></template>
    </i18n-t>

    <div v-if="loading" class="flex items-center gap-2 py-6 text-[13px] text-muted-foreground">
      <Spinner class="size-4" /> {{ $t("sites.migration.bulk.loading") }}
    </div>
    <InfoBanner v-else-if="error" variant="destructive" class="mt-4" data-testid="bulk-error">
      <div>
        <p class="font-medium">{{ $t("sites.migration.bulk.loadFailed") }}</p>
        <p class="break-all">{{ error }}</p>
      </div>
    </InfoBanner>
    <div v-else-if="plan && !plan.source_found && plan.unmapped?.length" class="mt-4" data-testid="bulk-unreadable">
      <p class="mb-2 text-[13px] text-muted-foreground">
        {{ $t("sites.migration.bulk.unreadable", { tool: toolLabel(plan.tool) }) }}
      </p>
      <MigrationPreview :preview="{ detected: [], tool: plan.tool, contents: null, unmapped: plan.unmapped }" />
    </div>
    <p v-else-if="plan && !plan.source_found" class="mt-4 text-[13px] text-muted-foreground" data-testid="bulk-not-found">
      {{ $t("sites.migration.bulk.notFound", { tool: toolLabel(plan.tool) }) }}
    </p>
    <template v-else-if="plan">
      <p v-if="!hasWork" class="mt-4 text-[13px] text-muted-foreground" data-testid="bulk-nothing">
        {{ $t("sites.migration.bulk.nothing") }}
      </p>

      <section v-if="plan.parked.length" class="mt-4" data-testid="bulk-parked">
        <h3 class="text-[13px] font-semibold">{{ $t("sites.migration.bulk.parked") }}</h3>
        <ul class="mt-1.5 space-y-1 text-xs">
          <li v-for="d in plan.parked" :key="d.path" class="flex items-center gap-2">
            <span class="break-all font-mono">{{ tildify(d.path, home) }}</span>
            <span v-if="d.already_parked" class="text-faint">{{ $t("sites.migration.bulk.alreadyParked") }}</span>
          </li>
        </ul>
      </section>

      <section v-if="plan.sites.length" class="mt-4" data-testid="bulk-sites">
        <h3 class="text-[13px] font-semibold">{{ $t("sites.migration.bulk.sites") }}</h3>
        <div class="mt-1.5 overflow-hidden rounded-lg border">
          <div
            class="grid grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)_minmax(0,1.5fr)_7.5rem] gap-x-3 border-b bg-sidebar px-3 py-1.5 text-[11px] font-medium text-muted-foreground"
          >
            <span>{{ $t("sites.migration.bulk.colSite") }}</span>
            <span>{{ $t("sites.migration.bulk.colFolder") }}</span>
            <span>{{ $t("sites.migration.bulk.colAction") }}</span>
            <span>{{ $t("sites.migration.bulk.colNotes") }}</span>
          </div>
          <template v-for="s in plan.sites" :key="s.path">
            <div
              :class="[
                'grid grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)_minmax(0,1.5fr)_7.5rem] items-center gap-x-3 border-b px-3 py-1.5 text-xs last:border-b-0',
                s.conflict ? 'opacity-60' : '',
              ]"
              :data-site="s.name"
              :data-conflict="s.conflict ? 'true' : undefined"
              data-testid="bulk-site"
            >
              <span class="truncate font-mono font-semibold">{{ s.name }}</span>
              <span class="truncate font-mono text-muted-foreground">{{ tildify(s.path, home) }}</span>
              <span :class="s.conflict ? 'text-warning' : 'text-muted-foreground'">
                {{ actionText(s) }}
                <template v-if="!s.conflict && s.project_file_exists">
                  ·
                  <i18n-t
                    scope="global"
                    :keypath="s.action === 'already_site' ? 'sites.migration.bulk.hasFile' : 'sites.migration.bulk.appliesFile'"
                    tag="span"
                  >
                    <template #file><code class="font-mono">.yerd.toml</code></template>
                  </i18n-t>
                </template>
                <template v-else-if="!s.conflict && s.contents !== undefined">
                  ·
                  <i18n-t scope="global" keypath="sites.migration.bulk.writes" tag="span">
                    <template #file><code class="font-mono">.yerd.toml</code></template>
                  </i18n-t>
                </template>
              </span>
              <button
                v-if="hasDetails(s)"
                type="button"
                class="inline-flex items-center gap-1 whitespace-nowrap text-brand hover:underline"
                :aria-expanded="expanded.has(s.path)"
                data-testid="bulk-site-toggle"
                @click="toggle(s.path)"
              >
                <template v-if="notesCount(s)">
                  {{ $t("sites.migration.bulk.notes", { count: notesCount(s) }, notesCount(s)) }}
                </template>
                <template v-else>—</template>
                <ChevronDown :class="expanded.has(s.path) ? 'size-3.5 rotate-180' : 'size-3.5'" aria-hidden="true" />
              </button>
              <span v-else class="text-faint">—</span>
            </div>
            <div v-if="hasDetails(s) && expanded.has(s.path)" class="border-b bg-background px-3 py-2.5">
              <MigrationPreview
                :preview="{
                  detected: [],
                  tool: plan.tool,
                  contents: s.contents ?? null,
                  unmapped: s.unmapped ?? [],
                }"
              />
            </div>
          </template>
        </div>
      </section>

      <section v-if="plan.proxies.length" class="mt-4" data-testid="bulk-proxies">
        <h3 class="text-[13px] font-semibold">{{ $t("sites.migration.bulk.proxies") }}</h3>
        <ul class="mt-1.5 space-y-1 text-xs">
          <li
            v-for="x in plan.proxies"
            :key="x.name"
            :class="['flex flex-wrap items-center gap-x-2', x.conflict ? 'opacity-60' : '']"
          >
            <span class="font-mono font-semibold">{{ x.name }}</span>
            <span class="text-muted-foreground">→</span>
            <span class="break-all font-mono text-muted-foreground">{{ x.url }}</span>
            <span v-if="x.secure" class="text-success">HTTPS</span>
            <span v-if="x.conflict" class="text-warning">{{ x.conflict }}</span>
          </li>
        </ul>
      </section>

      <section v-if="plan.unmapped?.length" class="mt-4">
        <MigrationPreview
          :preview="{ detected: [], tool: plan.tool, contents: null, unmapped: plan.unmapped }"
        />
        <p class="mt-1 text-[11px] text-faint">{{ $t("sites.migration.bulk.registryNotes") }}</p>
      </section>

      <section v-if="withProcesses.length" class="mt-4 rounded-lg border px-3.5 py-3" data-testid="bulk-processes">
        <div class="flex items-center justify-between gap-4">
          <div>
            <p class="text-[13px] font-semibold">{{ $t("sites.migration.bulk.processes") }}</p>
            <p class="mt-0.5 text-xs text-muted-foreground">{{ $t("sites.migration.bulk.processesIntro") }}</p>
          </div>
          <Switch
            v-model="allowProcesses"
            :aria-label="$t('sites.migration.bulk.allowProcesses')"
            data-testid="bulk-allow-processes"
          />
        </div>
        <ul class="mt-2.5 space-y-2">
          <li v-for="s in withProcesses" :key="s.path">
            <p class="font-mono text-xs font-semibold">{{ s.name }}</p>
            <div v-for="p in s.processes ?? []" :key="p.name" class="mt-1">
              <p class="text-[11px] text-muted-foreground">
                <span class="font-mono text-foreground">{{ p.name }}</span>
                · {{ kindLabel(p.kind) }} · {{ modeLabel(p.mode) }}
              </p>
              <pre
                class="mt-0.5 whitespace-pre-wrap break-all rounded-md bg-sidebar px-2.5 py-1 font-mono text-[11px] text-foreground"
              >{{ p.command }}</pre>
            </div>
          </li>
        </ul>
      </section>
    </template>

    <template #footer>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canImport" data-testid="bulk-import" @click="accept">
        <FileInput /> {{ $t("sites.migration.bulk.import") }}
      </Button>
    </template>
  </DialogFrame>
</template>
