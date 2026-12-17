<script setup lang="ts">
import { computed } from "vue";

import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import type { MigrationPreview, MigrationTool } from "@/ipc/types";
import { toolLabel } from "@/lib/migration";

/**
 * Another tool's settings for one folder: a tool picker when several tools
 * know it, the `.yerd.toml` they translate to, and the settings that are not
 * imported with the daemon's reason for each. Picking a tool only emits; the
 * owner re-requests the preview. Shared by the Link dialog, the site import
 * dialog and the bulk import dialog.
 */
const props = defineProps<{
  preview: Pick<MigrationPreview, "detected" | "tool" | "contents" | "unmapped">;
}>();

const emit = defineEmits<{ pick: [tool: MigrationTool] }>();

const options = computed(() => props.preview.detected.map((t) => ({ value: t, label: toolLabel(t) })));

function pick(value: string): void {
  const tool = props.preview.detected.find((t) => t === value);
  if (tool) emit("pick", tool);
}
</script>

<template>
  <div class="space-y-3" data-testid="migration-preview">
    <div v-if="preview.detected.length > 1" class="flex flex-wrap items-center gap-3">
      <span class="text-[13px] font-semibold">{{ $t("sites.migration.importFrom") }}</span>
      <SegmentedControl
        :model-value="preview.tool ?? ''"
        :options="options"
        :aria-label="$t('sites.migration.importFrom')"
        data-testid="migration-tool-picker"
        @update:model-value="pick"
      />
    </div>
    <p v-if="preview.detected.length > 1 && !preview.tool" class="text-xs text-muted-foreground">
      {{ $t("sites.migration.pickTool") }}
    </p>
    <div v-if="preview.contents !== null">
      <i18n-t scope="global" keypath="sites.migration.writesFile" tag="p" class="text-[13px] font-semibold">
        <template #file><code class="font-mono">.yerd.toml</code></template>
      </i18n-t>
      <pre
        class="mt-1.5 max-h-48 overflow-auto whitespace-pre-wrap break-all rounded-md bg-sidebar px-2.5 py-1.5 font-mono text-[12px] text-foreground"
        data-testid="migration-contents"
      >{{ preview.contents }}</pre>
    </div>
    <div v-if="preview.unmapped.length" data-testid="migration-unmapped">
      <p class="text-[13px] font-semibold">{{ $t("sites.migration.notImported") }}</p>
      <ul class="mt-1.5 space-y-1 text-xs">
        <li v-for="(note, i) in preview.unmapped" :key="`${note.setting}:${i}`" class="flex flex-wrap gap-x-1.5">
          <span class="font-mono text-foreground">{{ note.setting }}</span>
          <span v-if="note.value" class="break-all font-mono text-muted-foreground">{{ note.value }}</span>
          <span class="text-muted-foreground">· {{ note.reason }}</span>
        </li>
      </ul>
    </div>
  </div>
</template>
