<script setup lang="ts">
import { Copy, History, Play, Square } from "lucide-vue-next";
import { computed, nextTick, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import Spinner from "@/components/ui/Spinner.vue";
import { type IpcError, jobCancel, pollJobToEnd, runTinker } from "@/ipc/client";
import type { JobState } from "@/ipc/types";
import { isMac } from "@/lib/shortcuts/platform";
import { loadTinkerHistory, rememberTinkerSnippet, snippetLabel } from "@/lib/tinkerHistory";
import { copyWithToast } from "@/lib/toastActions";

/**
 * Run a PHP snippet once in a Laravel site's application context. The daemon
 * runs it through `php artisan tinker` as a job; this polls the job, shows its
 * output, and keeps the last snippets per site in `localStorage`. Closing the
 * dialog mid-run cancels the job.
 */
const props = defineProps<{ open: boolean; site: string }>();
const emit = defineEmits<{ "update:open": [boolean] }>();

const { t } = useI18n();
const code = ref("");
const output = ref<string[]>([]);
const outcome = ref<JobState | null>(null);
const error = ref("");
const running = ref(false);
/** Following the job failed and so did cancelling it: the id is kept so Cancel can retry. */
const stranded = ref(false);
const busy = computed(() => running.value || stranded.value);
const history = ref<string[]>([]);
const editor = ref<HTMLTextAreaElement | null>(null);
const box = ref<HTMLElement | null>(null);

let jobId: string | null = null;
let generation = 0;
let cancelPending = false;
/** The site the draft and output belong to; the dialog outlives a site switch. */
let ownedSite = props.site;

const runShortcut = computed(() => (isMac() ? "⌘↵" : "Ctrl+Enter"));
const canRun = computed(() => !busy.value && code.value.trim().length > 0);

watch(
  () => [props.open, props.site] as const,
  ([open, site]) => {
    if (site !== ownedSite) {
      ownedSite = site;
      void stop();
      code.value = "";
      output.value = [];
      outcome.value = null;
      error.value = "";
    }
    if (!open) {
      void stop();
      return;
    }
    history.value = loadTinkerHistory(props.site);
    if (!code.value.trim()) code.value = history.value[0] ?? "";
    void nextTick(() => editor.value?.focus());
  },
  { immediate: true },
);

onUnmounted(() => void stop());

async function stop(): Promise<void> {
  generation += 1;
  const id = jobId;
  jobId = null;
  running.value = false;
  stranded.value = false;
  if (id) await jobCancel(id).catch(() => undefined);
}

/**
 * Cancel job `id`; true once it no longer holds the dialog. `not_found` counts:
 * the job already ended and the daemon pruned it. Any other failure leaves the
 * job possibly running.
 */
async function release(id: string): Promise<boolean> {
  return jobCancel(id).then(
    () => true,
    (e: Partial<IpcError> | undefined) => e?.code === "not_found",
  );
}

async function scrollToEnd(): Promise<void> {
  await nextTick();
  if (box.value) box.value.scrollTop = box.value.scrollHeight;
}

async function run(): Promise<void> {
  if (!canRun.value) return;
  const gen = ++generation;
  const snippet = code.value;
  history.value = rememberTinkerSnippet(props.site, snippet);
  output.value = [];
  outcome.value = null;
  error.value = "";
  running.value = true;
  cancelPending = false;
  try {
    const id = await runTinker(props.site, snippet);
    if (gen !== generation) {
      await jobCancel(id).catch(() => undefined);
      return;
    }
    jobId = id;
    if (cancelPending) await jobCancel(id).catch(() => undefined);
    const final = await pollJobToEnd(
      id,
      (lines) => {
        if (gen !== generation) return;
        output.value.push(...lines);
        void scrollToEnd();
      },
      () => gen === generation,
      250,
      2,
    );
    if (gen !== generation) return;
    outcome.value = final.state;
    error.value = final.state === "failed" ? (final.error ?? "") : "";
  } catch (e) {
    if (gen !== generation) return;
    const released = jobId ? await release(jobId) : true;
    if (gen !== generation) return;
    stranded.value = !released;
    outcome.value = "failed";
    error.value = (e as IpcError).message;
  } finally {
    if (gen === generation) {
      running.value = false;
      if (!stranded.value) jobId = null;
    }
  }
}

/**
 * Cancel the current job. While a run is followed, its poll reports the
 * outcome; a stranded job (see `stranded`) is released once a cancel succeeds.
 */
async function cancel(): Promise<void> {
  if (!jobId) {
    cancelPending = running.value;
    return;
  }
  const id = jobId;
  const released = await release(id);
  if (released && stranded.value && jobId === id) {
    stranded.value = false;
    jobId = null;
  }
}

function onKeydown(e: KeyboardEvent): void {
  if (e.isComposing) return;
  if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
    e.preventDefault();
    void run();
    return;
  }
  if (e.key === "Tab" && !e.shiftKey && !e.altKey && !e.metaKey && !e.ctrlKey) {
    e.preventDefault();
    const el = e.target as HTMLTextAreaElement;
    const { selectionStart: start, selectionEnd: end } = el;
    code.value = `${code.value.slice(0, start)}    ${code.value.slice(end)}`;
    void nextTick(() => el.setSelectionRange(start + 4, start + 4));
  }
}

function pick(snippet: string): void {
  code.value = snippet;
  void nextTick(() => editor.value?.focus());
}

async function copy(): Promise<void> {
  await copyWithToast(output.value.join("\n"), { title: t("sites.tinker.copied") });
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('sites.tinker.title', { site })"
    width="xl"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex flex-col gap-3">
      <textarea
        ref="editor"
        v-model="code"
        data-testid="tinker-code"
        :aria-label="$t('sites.tinker.codeLabel')"
        :placeholder="$t('sites.tinker.placeholder')"
        spellcheck="false"
        autocapitalize="off"
        autocomplete="off"
        class="h-40 w-full resize-y rounded-lg border bg-background p-3 font-mono text-xs leading-5 outline-none focus-visible:ring-2 focus-visible:ring-ring"
        @keydown="onKeydown"
      />

      <div class="flex items-center gap-2">
        <Button v-if="!busy" data-testid="tinker-run" :disabled="!canRun" @click="run">
          <Play /> {{ $t("sites.tinker.run") }}
          <span class="text-[11px] opacity-70">{{ runShortcut }}</span>
        </Button>
        <Button v-else variant="outline" data-testid="tinker-cancel" @click="cancel">
          <Square /> {{ $t("sites.tinker.cancel") }}
        </Button>
        <DropdownMenu>
          <DropdownMenuTrigger as-child>
            <Button variant="outline" data-testid="tinker-history" :disabled="!history.length">
              <History /> {{ $t("sites.tinker.history") }}
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="start" class="max-w-md">
            <DropdownMenuItem
              v-for="(snippet, i) in history"
              :key="i"
              data-testid="tinker-history-item"
              class="font-mono text-xs"
              @select="pick(snippet)"
            >
              {{ snippetLabel(snippet) }}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
        <span class="ml-auto flex items-center gap-1.5 text-xs" data-testid="tinker-status">
          <template v-if="running"><Spinner class="size-3.5" /> {{ $t("sites.tinker.running") }}</template>
          <span v-else-if="outcome === 'succeeded'" class="text-success">{{ $t("sites.tinker.succeeded") }}</span>
          <span v-else-if="outcome === 'failed'" class="text-destructive">{{ $t("sites.tinker.failed") }}</span>
          <span v-else-if="outcome === 'cancelled'" class="text-muted-foreground">{{ $t("sites.tinker.cancelled") }}</span>
        </span>
      </div>

      <pre
        ref="box"
        data-testid="tinker-output"
        class="h-[min(18rem,40vh)] overflow-y-auto whitespace-pre-wrap break-all rounded-lg border bg-sidebar p-3.5 font-mono text-[11px] leading-[20px] text-foreground"
      ><template v-if="output.length"><span v-for="(line, i) in output" :key="i" class="block">{{ line || " " }}</span></template><span v-else class="text-faint">{{ $t("sites.tinker.noOutput") }}</span><span v-if="error" class="mt-2 block text-destructive" data-testid="tinker-error">{{ error }}</span></pre>
    </div>

    <template #footer-start>{{ $t("sites.tinker.hint") }}</template>
    <template #footer>
      <Button variant="outline" :disabled="!output.length" @click="copy"><Copy /> {{ $t("common.copy") }}</Button>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.close") }}</Button>
    </template>
  </DialogFrame>
</template>
