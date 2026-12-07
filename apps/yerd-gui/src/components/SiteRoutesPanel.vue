<script setup lang="ts">
import { Plus, Route, Trash2 } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import EmptyState from "@/components/ui/EmptyState.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { useToast } from "@/composables/useToast";
import { addRouteRule, IpcError, listRoutes, removeRouteRule } from "@/ipc/client";
import type { RouteRuleEntry, SiteEntry } from "@/ipc/types";

const props = defineProps<{
  site: SiteEntry;
}>();

const { t } = useI18n();
const toast = useToast();

/** This panel owns its own data end to end. Routing rules are not part of
 *  `SiteEntry`, so unlike the domains panel there is nothing for the parent to
 *  reload - it refetches itself after every mutation and emits nothing. */
const rules = ref<RouteRuleEntry[]>([]);
const loading = ref(false);

/** Non-null while an IPC action is in flight; the value is a per-action key
 *  (`add:<prefix>` / `remove:<prefix>`) so exactly one row shows a spinner while
 *  every control is disabled. */
const busy = ref<string | null>(null);

const newPrefix = ref("");
const newTarget = ref("");

const siteRules = computed(() =>
  rules.value.filter((r) => r.site === props.site.name).sort((a, b) => a.prefix.localeCompare(b.prefix)),
);

const prefixError = computed(() => {
  const v = newPrefix.value.trim();
  if (v === "") return null;
  return v.startsWith("/") ? null : t("siteRoutes.prefixError");
});

const canAdd = computed(
  () =>
    newPrefix.value.trim() !== "" &&
    newTarget.value.trim() !== "" &&
    prefixError.value === null &&
    busy.value === null,
);

/** Monotonic id of the most recent `reload` call. Switching sites quickly can
 *  leave two fetches in flight; only the newest may touch `rules`, `loading` or
 *  raise a toast, so a slow earlier response cannot overwrite a newer one. */
let reloadId = 0;

async function reload(): Promise<void> {
  const id = ++reloadId;
  loading.value = true;
  try {
    const next = await listRoutes();
    if (id !== reloadId) return;
    rules.value = next;
  } catch (e) {
    if (id !== reloadId) return;
    toast.error(t("siteRoutes.loadFailed"), (e as IpcError).message);
  } finally {
    if (id === reloadId) loading.value = false;
  }
}

// Refetch when the panel is pointed at a different site: the sidebar keeps a
// single instance and swaps the `site` prop rather than remounting.
watch(
  () => props.site.name,
  () => {
    newPrefix.value = "";
    newTarget.value = "";
    void reload();
  },
  { immediate: true },
);

/** Run one IPC mutation behind the shared busy flag, toasting the outcome and
 *  refetching on success. Daemon-authoritative rejections (a duplicate prefix,
 *  an absolute or `..`-containing target) arrive as a thrown `IpcError`. */
async function run(key: string, fn: () => Promise<void>, ok: string): Promise<void> {
  if (busy.value !== null) return;
  busy.value = key;
  try {
    await fn();
    toast.success(ok);
    await reload();
  } catch (e) {
    toast.error(t("siteRoutes.changeFailed"), (e as IpcError).message);
  } finally {
    busy.value = null;
  }
}

function add(): void {
  const prefix = newPrefix.value.trim();
  const target = newTarget.value.trim();
  if (!canAdd.value) return;
  void run(
    `add:${prefix}`,
    async () => {
      await addRouteRule(props.site.name, prefix, target);
      newPrefix.value = "";
      newTarget.value = "";
    },
    t("siteRoutes.added", { prefix, target }),
  );
}

function remove(prefix: string): void {
  void run(`remove:${prefix}`, () => removeRouteRule(props.site.name, prefix), t("siteRoutes.removed", { prefix }));
}
</script>

<template>
  <div class="space-y-4">
    <div v-if="loading && siteRules.length === 0" class="flex justify-center py-4">
      <Spinner class="size-5" />
    </div>

    <ul v-else-if="siteRules.length" class="space-y-1.5">
      <li
        v-for="r in siteRules"
        :key="r.prefix"
        class="flex items-center gap-2 rounded-md border bg-card px-3 py-2"
      >
        <span class="truncate font-mono text-sm">{{ r.prefix }}</span>
        <span class="shrink-0 text-muted-foreground">&rarr;</span>
        <span class="truncate font-mono text-sm text-muted-foreground">{{ r.target }}</span>

        <div class="ml-auto flex shrink-0 items-center gap-1">
          <Spinner v-if="busy === `remove:${r.prefix}`" class="size-4" />
          <Button
            variant="ghost"
            size="icon"
            :disabled="busy !== null"
            :title="$t('siteRoutes.removeTitle', { prefix: r.prefix })"
            :aria-label="$t('siteRoutes.removeLabel', { prefix: r.prefix })"
            @click="remove(r.prefix)"
          >
            <Trash2 class="size-4" />
          </Button>
        </div>
      </li>
    </ul>

    <EmptyState v-else :icon="Route" :title="$t('siteRoutes.empty')" />

    <div>
      <label for="add-route-prefix" class="text-sm font-medium">{{ $t("siteRoutes.addHeading") }}</label>
      <div class="mt-2 flex gap-2">
        <Input
          id="add-route-prefix"
          v-model="newPrefix"
          placeholder="/api"
          :aria-label="$t('siteRoutes.prefixLabel')"
          class="min-w-0 flex-1"
          @keydown.enter="add"
        />
        <Input
          id="add-route-target"
          v-model="newTarget"
          placeholder="api/index.php"
          :aria-label="$t('siteRoutes.targetLabel')"
          class="min-w-0 flex-1"
          @keydown.enter="add"
        />
        <Button :disabled="!canAdd" @click="add">
          <Spinner v-if="busy?.startsWith('add:')" class="size-4" />
          <Plus v-else class="size-4" /> {{ $t("common.add") }}
        </Button>
      </div>
      <InfoBanner v-if="prefixError" variant="destructive" class="mt-4">
        {{ prefixError }}
      </InfoBanner>
      <InfoBanner v-else class="mt-4">
        <i18n-t scope="global" keypath="siteRoutes.explainer" tag="span">
          <template #php><code class="font-mono">.php</code></template>
        </i18n-t>
      </InfoBanner>
    </div>

    <InfoBanner>
      <i18n-t scope="global" keypath="siteRoutes.spaNote" tag="span">
        <template #html><code class="font-mono">index.html</code></template>
        <template #php><code class="font-mono">index.php</code></template>
      </i18n-t>
    </InfoBanner>
  </div>
</template>
