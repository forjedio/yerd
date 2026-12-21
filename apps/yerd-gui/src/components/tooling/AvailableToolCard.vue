<script setup lang="ts">
import {
  Download,
  ExternalLink,
  FolderOpen,
  Link,
  RefreshCw,
  XCircle,
} from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { ToolStatus } from "@/ipc/types";
import {
  foundButUnusable,
  foundNote,
  installLabel,
  monogram,
  tileName,
  toolDescription,
} from "@/lib/tooling";

/**
 * One available tool tile in the Tooling grid: idle (Install, or Install
 * Yerd's copy over an external one), blocked on Composer, installing, or
 * failed. The view owns the install; this tile only renders its state and
 * emits intents.
 */
defineProps<{
  tool: ToolStatus;
  state: "idle" | "installing" | "failed";
  /** Needs Yerd's own Composer before it can install. */
  blocked: boolean;
  /** Another mutation is running, so every action waits. */
  locked: boolean;
  /** The latest streamed log line while installing. */
  detail?: string;
  error?: string;
}>();

const emit = defineEmits<{
  install: [];
  installComposer: [];
  showLog: [];
  reveal: [string];
}>();
</script>

<template>
  <div
    :class="[
      'flex flex-col rounded-[10px] border p-3.5',
      state === 'installing'
        ? 'border-brand/40 bg-brand/5'
        : state === 'failed'
          ? 'border-destructive/40 bg-destructive/5'
          : 'bg-card',
    ]"
    :data-testid="`tool-card-${tool.id}`"
    :data-state="state"
  >
    <div class="flex items-start gap-2.5">
      <span
        class="flex size-8 shrink-0 items-center justify-center rounded-md border bg-background font-mono text-[11px] text-muted-foreground"
        aria-hidden="true"
      >
        {{ monogram(tool) }}
      </span>
      <div class="min-w-0 flex-1">
        <div class="truncate text-sm font-semibold" :title="tileName(tool)">{{ tileName(tool) }}</div>
        <div class="mt-0.5 flex min-w-0 items-center gap-1 text-[11px]">
          <span v-if="state === 'failed'" class="flex items-center gap-1 font-medium text-destructive">
            <XCircle class="size-3" aria-hidden="true" /> {{ $t("tooling.card.installFailed") }}
          </span>
          <span v-else-if="state === 'installing'" class="flex items-center gap-1 font-medium text-brand">
            <Spinner class="size-3 text-brand" /> {{ $t("tooling.card.installing") }}
          </span>
          <span v-else-if="tool.external" class="flex min-w-0 items-center gap-1 font-medium text-warning">
            <ExternalLink class="size-3 shrink-0" aria-hidden="true" />
            <span class="truncate">
              {{ $t("tooling.card.external") }}
              <template v-if="tool.external_version">{{ tool.external_version }}</template>
            </span>
          </span>
          <span
            v-else-if="tool.binaries.length"
            class="truncate font-mono text-muted-foreground"
            :title="tool.binaries.join(' ')"
          >
            {{ tool.binaries.join(" ") }}
          </span>
          <span v-else class="truncate text-muted-foreground">{{ $t("tooling.offPath") }}</span>
        </div>
      </div>
      <button
        v-if="state === 'installing'"
        type="button"
        class="shrink-0 pt-0.5 text-xs font-medium text-brand hover:underline"
        @click="emit('showLog')"
      >
        {{ $t("tooling.showLog") }}
      </button>
      <template v-else-if="state === 'idle'">
        <Button
          v-if="tool.external"
          variant="outline"
          size="sm"
          class="h-7 shrink-0 border-brand/40 px-2.5 text-brand hover:text-brand"
          :disabled="locked || blocked"
          @click="emit('install')"
        >
          <Download class="!size-3.5" /> {{ $t("tooling.card.installYerdCopy") }}
        </Button>
        <Button
          v-else
          size="sm"
          class="h-7 shrink-0 px-2.5"
          :disabled="locked || blocked"
          @click="emit('install')"
        >
          <Download class="!size-3.5" /> {{ installLabel(tool) }}
        </Button>
      </template>
    </div>

    <template v-if="state === 'failed'">
      <p class="mt-2.5 break-words text-xs text-destructive" data-testid="tool-card-error">
        {{ error }}
      </p>
      <div class="mt-3 grid grid-cols-2 gap-2">
        <Button variant="outline" size="sm" @click="emit('showLog')">{{ $t("tooling.showLog") }}</Button>
        <Button size="sm" :disabled="locked" @click="emit('install')">
          <RefreshCw /> {{ $t("tooling.card.tryAgain") }}
        </Button>
      </div>
    </template>

    <template v-else>
      <p class="mt-2.5 text-xs leading-relaxed text-muted-foreground">
        {{ toolDescription(tool.id) }}
      </p>

      <template v-if="state === 'installing'">
        <div
          class="mt-3 h-1.5 overflow-hidden rounded-full bg-muted"
          role="progressbar"
          :aria-label="$t('tooling.card.installingName', { name: tool.display_name })"
        >
          <div class="h-full w-1/3 animate-pulse rounded-full bg-brand/60" />
        </div>
        <p
          class="mt-2 truncate font-mono text-[11px] text-muted-foreground"
          data-testid="tool-card-detail"
        >
          {{ detail || $t("tooling.starting") }}
        </p>
      </template>

      <template v-else-if="tool.external || foundButUnusable(tool)">
        <div
          v-if="tool.external_path"
          class="mt-3 flex items-center gap-2 rounded-md border bg-background px-2.5 py-2"
        >
          <div class="min-w-0 flex-1">
            <div class="text-[10px] font-medium uppercase tracking-[0.6px] text-faint">
              {{ $t("tooling.card.location") }}
            </div>
            <div
              v-if="tool.external"
              class="truncate font-mono text-xs"
              :title="tool.external_path"
              data-testid="tool-card-location"
            >
              {{ tool.external_path }}
            </div>
            <div
              v-else
              class="break-words text-xs"
              :title="tool.external_path"
              data-testid="tool-card-found"
            >
              {{ foundNote(tool) }}
            </div>
          </div>
          <Button
            variant="ghost"
            size="icon"
            class="size-7 shrink-0 text-muted-foreground"
            :aria-label="$t('tooling.card.reveal', { path: tool.external_path })"
            @click="emit('reveal', tool.external_path)"
          >
            <FolderOpen class="!size-3.5" />
          </Button>
        </div>
        <p
          v-if="tool.external"
          class="mt-2.5 text-[11px] leading-relaxed text-faint"
          data-testid="tool-card-note"
        >
          {{ $t("tooling.card.externalNote", { name: tool.binaries[0] ?? tool.display_name }) }}
        </p>
      </template>

      <div
        v-if="state === 'idle' && blocked"
        class="mt-3 flex items-center gap-1.5 rounded-md bg-warning/15 px-3 py-2 text-xs text-warning"
        data-testid="tool-card-needs-composer"
      >
        <Link class="size-3.5 shrink-0" aria-hidden="true" />
        <span>{{ $t("tooling.card.needsComposer") }}</span>
        <button
          type="button"
          class="font-medium text-brand hover:underline disabled:pointer-events-none disabled:opacity-50"
          :disabled="locked"
          @click="emit('installComposer')"
        >
          {{ $t("tooling.card.installFirst") }}
        </button>
      </div>
    </template>
  </div>
</template>
