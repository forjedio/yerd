<script setup lang="ts">
import { Copy, TriangleAlert } from "lucide-vue-next";
import { computed, ref, watch } from "vue";

import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { CARD, SECTION_LABEL } from "@/components/ui/styles";
import { useToast } from "@/composables/useToast";
import {
  IpcError,
  laravelGoStatus,
  laravelRustStatus,
  setLaravelGoServer,
  setLaravelRustServer,
} from "@/ipc/client";
import type { LaravelGoStatus, LaravelRustStatus } from "@/ipc/types";
import { copyWithToast } from "@/lib/toastActions";

/**
 * The LARAVEL RUST or LARAVEL GO card of the site inspector, shown for sites
 * served by the app's own dev server: the loopback address Yerd proxies the
 * site to, the "Run with Yerd" switch that adds or removes the managed
 * `laravel-rust` / `laravel-go` process, the command to run by hand when Yerd
 * doesn't manage it, and a warning with the line to add when the app's
 * bootstrap file doesn't trust Yerd's proxy. For Laravel Go it also shows the
 * daemon's message when the Go the server would run is missing or too old.
 * The status is not part of `SiteEntry`, so the card fetches its own and
 * refetches after a toggle, on a new site, or when the parent calls the
 * exposed `refresh` after the Processes card changed the site's processes.
 */
const props = defineProps<{
  /** The site; the daemon keys app state by its name. */
  site: { name: string };
  /** Which app framework the site is. */
  framework: "laravel_rust" | "laravel_go";
}>();

type AppStatus = LaravelRustStatus | LaravelGoStatus;

interface FrameworkView {
  label: string;
  testId: string;
  appFile: string;
  where: string;
  load: (site: string) => Promise<AppStatus>;
  setServer: (site: string, enabled: boolean) => Promise<void>;
}

const FRAMEWORKS: Record<"laravel_rust" | "laravel_go", FrameworkView> = {
  laravel_rust: {
    label: "Laravel Rust",
    testId: "laravel-rust",
    appFile: "src/app.rs",
    where: "",
    load: laravelRustStatus,
    setServer: setLaravelRustServer,
  },
  laravel_go: {
    label: "Laravel Go",
    testId: "laravel-go",
    appFile: "bootstrap/app.go",
    where: ", inside the Middleware func,",
    load: laravelGoStatus,
    setServer: setLaravelGoServer,
  },
};

const view = computed(() => FRAMEWORKS[props.framework]);

const emit = defineEmits<{
  /** The toggle added or removed the site's managed process. */
  processesChanged: [];
}>();

const toast = useToast();

const status = ref<AppStatus | null>(null);

const goProblem = computed(() =>
  status.value !== null && "go_problem" in status.value ? status.value.go_problem : undefined,
);
const loading = ref(false);
/** Why the last load failed, so a card that never loaded can offer a retry. */
const loadError = ref<string | null>(null);
const toggling = ref(false);

/** Monotonic id of the latest `reload`, so a slow earlier response can't land after a site switch. */
let reloadId = 0;

async function reload(): Promise<void> {
  const id = ++reloadId;
  const site = props.site.name;
  const fw = view.value;
  loading.value = true;
  try {
    const next = await fw.load(site);
    if (id === reloadId) {
      status.value = next;
      loadError.value = null;
    }
  } catch (e) {
    if (id === reloadId) {
      loadError.value = (e as IpcError).message;
      toast.error(`Could not load ${fw.label} status`, loadError.value);
    }
  } finally {
    if (id === reloadId) loading.value = false;
  }
}

watch(
  [() => props.site.name, () => props.framework],
  () => {
    status.value = null;
    loadError.value = null;
    void reload();
  },
  { immediate: true },
);

async function toggle(enabled: boolean): Promise<void> {
  if (toggling.value) return;
  const site = props.site.name;
  toggling.value = true;
  try {
    await view.value.setServer(site, enabled);
    emit("processesChanged");
  } catch (e) {
    toast.error(
      enabled ? "Couldn't start serving with Yerd" : "Couldn't stop serving with Yerd",
      (e as IpcError).message,
    );
  } finally {
    toggling.value = false;
    if (props.site.name === site) void reload();
  }
}

defineExpose({ refresh: reload });

function copy(text: string, what: string): void {
  void copyWithToast(text, { title: `Copied ${what}` }, `Couldn't copy ${what}`);
}

const ROW = "flex min-h-14 items-center justify-between gap-4 px-4 py-2.5";
</script>

<template>
  <section>
    <h3 :class="['mb-2 px-1', SECTION_LABEL]">{{ view.label }}</h3>
    <div :class="['divide-y overflow-hidden', CARD]" :data-testid="`${view.testId}-card`">
      <div v-if="status === null && loading" class="flex h-11 items-center justify-center">
        <Spinner class="size-4" />
      </div>
      <p
        v-if="status === null && !loading && loadError !== null"
        class="flex items-center justify-between gap-4 px-4 py-3 text-xs text-destructive"
        role="alert"
        :data-testid="`${view.testId}-error`"
      >
        <span class="min-w-0 truncate" :title="loadError">Couldn't load {{ view.label }} status: {{ loadError }}</span>
        <button type="button" class="shrink-0 font-medium text-brand hover:underline" @click="reload">
          Retry
        </button>
      </p>
      <template v-if="status">
        <div
          v-if="goProblem"
          class="bg-warning/5 px-4 py-2.5"
          role="alert"
          data-testid="laravel-go-go-problem"
        >
          <p class="flex items-center gap-1.5 text-[13px] font-semibold text-warning">
            <TriangleAlert class="size-3.5 shrink-0" aria-hidden="true" />
            Go needs attention
          </p>
          <p class="selectable mt-0.5 text-[11.5px] text-muted-foreground">{{ goProblem }}</p>
        </div>

        <div :class="ROW">
          <div class="min-w-0">
            <p class="text-[13px] font-semibold">Address</p>
            <p class="truncate text-[11px] text-faint">Where Yerd sends this site's requests</p>
          </div>
          <span class="shrink-0 font-mono text-[13px]" :data-testid="`${view.testId}-address`">
            127.0.0.1:{{ status.port }}
          </span>
        </div>

        <div :class="ROW">
          <div class="min-w-0">
            <p class="text-[13px] font-semibold">Run with Yerd</p>
            <p class="truncate text-[11px] text-faint">Start the app on request as a site process</p>
          </div>
          <Switch
            :model-value="status.managed"
            :disabled="toggling"
            aria-label="Run with Yerd"
            @update:model-value="toggle"
          />
        </div>

        <div v-if="!status.managed" class="px-4 py-2.5" :data-testid="`${view.testId}-manual`">
          <p class="text-[13px] font-semibold">Run it yourself</p>
          <div class="mt-1.5 flex items-center gap-2 rounded-md border bg-background px-2.5 py-1.5">
            <code class="min-w-0 flex-1 truncate font-mono text-[12px]" :title="status.manual_command">
              {{ status.manual_command }}
            </code>
            <button
              type="button"
              class="shrink-0 rounded p-1 text-faint transition-colors hover:text-foreground"
              aria-label="Copy command"
              title="Copy command"
              @click="copy(status.manual_command, 'command')"
            >
              <Copy class="size-3.5" />
            </button>
          </div>
        </div>

        <div
          v-if="status.trust_proxies_hint"
          class="bg-warning/5 px-4 py-2.5"
          role="alert"
          :data-testid="`${view.testId}-hint`"
        >
          <p class="flex items-center gap-1.5 text-[13px] font-semibold text-warning">
            <TriangleAlert class="size-3.5 shrink-0" aria-hidden="true" />
            Proxy not trusted
          </p>
          <p class="mt-0.5 text-[11.5px] text-muted-foreground">
            Add this to <code class="font-mono">{{ view.appFile }}</code>{{ view.where }} so the app
            reads the HTTPS scheme and host Yerd forwards.
          </p>
          <div class="mt-1.5 flex items-center gap-2 rounded-md border border-warning/50 bg-background px-2.5 py-1.5">
            <code class="min-w-0 flex-1 truncate font-mono text-[12px]" :title="status.trust_proxies_hint">
              {{ status.trust_proxies_hint }}
            </code>
            <button
              type="button"
              class="shrink-0 rounded p-1 text-faint transition-colors hover:text-foreground"
              aria-label="Copy snippet"
              title="Copy snippet"
              @click="copy(status.trust_proxies_hint, 'snippet')"
            >
              <Copy class="size-3.5" />
            </button>
          </div>
        </div>
      </template>
    </div>
  </section>
</template>
