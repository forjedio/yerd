<script setup lang="ts">
import { computed } from "vue";
import { MoreHorizontal, RefreshCw, Trash2 } from "lucide-vue-next";

import WebToolDomain from "@/components/tooling/WebToolDomain.vue";
import Button from "@/components/ui/Button.vue";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import Spinner from "@/components/ui/Spinner.vue";
import type { ToolStatus } from "@/ipc/types";
import { componentLabel, isSelfManaged, monogram, tileName, updateReason } from "@/lib/tooling";

/**
 * One installed tool in the Tooling grid: monogram, name, version and its
 * commands (Adminer shows its domain instead). A tool with a known update gets
 * an amber border, the newer version and a visible Update button; otherwise
 * Update sits disabled in the "…" menu with its reason shown, since disabled
 * menu items take no hover. Yerd never uninstalls rustup, so its menu has no
 * Uninstall and it has no menu at all while its Update is visible. The view
 * owns every action; this tile only emits intents.
 */
const props = defineProps<{
  tool: ToolStatus;
  /** Another mutation is running, so every action waits. */
  locked: boolean;
  /** Needs Yerd's own Composer before it can update. */
  blocked: boolean;
  updating: boolean;
  uninstalling: boolean;
}>();

const emit = defineEmits<{
  update: [];
  uninstall: [];
  changed: [];
}>();

const name = computed(() => tileName(props.tool));
const reason = computed(() => updateReason(props.tool, props.blocked));
const showUpdate = computed(() => !!props.tool.update_available);
const rustc = computed(() => props.tool.components?.find((c) => c.name === "rustc"));
const version = computed(() => {
  if (isSelfManaged(props.tool) && rustc.value) return componentLabel(rustc.value);
  return props.tool.version;
});
</script>

<template>
  <div
    :class="[
      'flex flex-col rounded-[10px] border bg-card p-3.5',
      tool.update_available ? 'border-warning/50' : '',
    ]"
    :data-testid="`tool-tile-${tool.id}`"
  >
    <div class="flex items-start gap-2.5">
      <span
        class="flex size-8 shrink-0 items-center justify-center rounded-md border bg-background font-mono text-[11px] text-muted-foreground"
        aria-hidden="true"
      >
        {{ monogram(tool) }}
      </span>
      <div class="min-w-0 flex-1">
        <div class="truncate text-sm font-semibold" :title="name">{{ name }}</div>
        <div class="mt-0.5 flex min-w-0 flex-wrap items-center gap-x-1.5 font-mono text-[11px]">
          <span class="size-1.5 shrink-0 rounded-full bg-success" aria-hidden="true" />
          <span class="break-all text-success" :data-testid="`tool-version-${tool.id}`">
            {{ version ?? $t("tooling.view.installedChip") }}
          </span>
          <span
            v-if="tool.update_available"
            class="shrink-0 text-warning"
            :title="$t('tooling.view.versionAvailable', { version: tool.update_available })"
            :data-testid="`tool-update-${tool.id}`"
          >
            → {{ tool.update_available }}
          </span>
        </div>
      </div>
      <div class="flex shrink-0 items-center gap-1.5">
        <Button
          v-if="showUpdate"
          variant="outline"
          size="sm"
          :class="[
            'h-7 px-2.5',
            tool.update_available ? 'border-warning/50 text-warning hover:text-warning' : '',
          ]"
          :disabled="locked || blocked"
          :title="reason"
          :data-testid="`tool-update-button-${tool.id}`"
          @click="emit('update')"
        >
          <Spinner v-if="updating" class="size-3.5" />
          <RefreshCw v-else class="!size-3.5" />
          {{ $t("common.update") }}
        </Button>
        <DropdownMenu v-if="!isSelfManaged(tool) || !tool.update_available">
          <DropdownMenuTrigger as-child>
            <Button
              variant="outline"
              size="icon"
              class="h-7 w-[30px]"
              :disabled="locked"
              :aria-label="$t('tooling.view.moreActions', { name })"
              :data-testid="`tool-menu-${tool.id}`"
            >
              <Spinner v-if="uninstalling" class="size-3.5" />
              <MoreHorizontal v-else class="size-4" />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem
              v-if="!tool.update_available"
              :disabled="true"
              :title="reason"
              :data-testid="`tool-menu-update-${tool.id}`"
            >
              <RefreshCw class="size-4 self-start" />
              <span class="flex flex-col">
                <span>{{ $t("common.update") }}</span>
                <span class="text-xs text-muted-foreground">{{ reason }}</span>
              </span>
            </DropdownMenuItem>
            <DropdownMenuItem
              v-if="!isSelfManaged(tool)"
              class="text-destructive focus:bg-destructive/10 focus:text-destructive"
              :data-testid="`tool-menu-uninstall-${tool.id}`"
              @select="emit('uninstall')"
            >
              <Trash2 class="size-4" /> {{ $t("common.uninstall") }}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>

    <WebToolDomain v-if="tool.web_tool" :tool="tool" :locked="locked" @changed="emit('changed')" />
    <p
      v-else-if="tool.binaries.length"
      class="mt-2.5 truncate font-mono text-[11px] text-muted-foreground"
      :title="tool.binaries.join(' ')"
    >
      {{ tool.binaries.join(" ") }}
    </p>
    <p v-else class="mt-2.5 text-[11px] text-muted-foreground">{{ $t("tooling.offPath") }}</p>
  </div>
</template>
