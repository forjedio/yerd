<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";
import { CheckCircle2, LoaderCircle, TriangleAlert } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import type { PhpVersion } from "@/ipc/types";
import { parseInstallLine } from "@/lib/php";

/**
 * A PHP install's progress. Closing it never stops the install: Yerd keeps going
 * in the background, the sidebar shows the operation and a toast reports the
 * outcome. `detail` is the latest streamed job line; a per-file download line
 * drives the bar, anything else shows as text over an indeterminate bar.
 */
const props = defineProps<{
  open: boolean;
  version: PhpVersion;
  phase: "running" | "done" | "error";
  detail: string;
  error: string;
}>();

const emit = defineEmits<{ "update:open": [boolean] }>();

const { t } = useI18n();

const progress = computed(() => parseInstallLine(props.detail));

const line = computed(() => {
  const p = progress.value;
  if (!p) return props.detail || t("php.progress.preparing");
  return p.totalMb
    ? t("php.progress.downloadingOf", { file: p.file, done: p.doneMb, total: p.totalMb })
    : t("php.progress.downloading", { file: p.file, done: p.doneMb });
});

const title = computed(() => {
  if (props.phase === "done") return t("php.progress.installed", { version: props.version });
  if (props.phase === "error") return t("php.progress.failed", { version: props.version });
  return t("php.progress.installing", { version: props.version });
});
</script>

<template>
  <DialogFrame
    :open="open"
    :title="title"
    width="md"
    @update:open="(v: boolean) => emit('update:open', v)"
  >
    <template #title>
      <LoaderCircle v-if="phase === 'running'" class="size-4 shrink-0 animate-spin text-brand" />
      <CheckCircle2 v-else-if="phase === 'done'" class="size-4 shrink-0 text-success" />
      <TriangleAlert v-else class="size-4 shrink-0 text-destructive" />
      <span class="truncate">{{ title }}</span>
    </template>

    <div v-if="phase === 'running'" data-testid="install-progress">
      <div
        class="h-1.5 overflow-hidden rounded-full bg-muted"
        role="progressbar"
        :aria-valuenow="progress?.percent ?? undefined"
        aria-valuemin="0"
        aria-valuemax="100"
        :aria-label="$t('php.progress.installing', { version })"
      >
        <div
          v-if="progress?.percent != null"
          class="h-full rounded-full bg-brand transition-[width]"
          :style="{ width: `${progress.percent}%` }"
          data-testid="install-bar"
        />
        <div v-else class="h-full w-1/3 animate-pulse rounded-full bg-brand/60" data-testid="install-bar-indeterminate" />
      </div>
      <div class="mt-2.5 flex items-center gap-3 text-xs">
        <span class="min-w-0 flex-1 truncate text-muted-foreground" data-testid="install-line">{{ line }}</span>
        <span v-if="progress?.percent != null" class="shrink-0 font-mono text-faint">{{ progress.percent }}%</span>
      </div>
      <p class="mt-3 text-xs text-faint">
        {{ $t("php.progress.closeHint") }}
      </p>
    </div>
    <p v-else-if="phase === 'done'" class="text-sm text-muted-foreground">
      {{ $t("php.progress.ready", { version }) }}
    </p>
    <p v-else class="text-sm text-muted-foreground">{{ error }}</p>

    <template #footer>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.close") }}</Button>
    </template>
  </DialogFrame>
</template>
