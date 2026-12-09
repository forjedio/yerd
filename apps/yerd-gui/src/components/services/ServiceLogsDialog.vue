<script setup lang="ts">
import LogTailDialog from "@/components/LogTailDialog.vue";
import { serviceLogs } from "@/ipc/client";
import type { ServiceStatus } from "@/ipc/types";

/** A service's live log tail. */
const props = defineProps<{
  open: boolean;
  service: ServiceStatus | null;
  title: string;
}>();

const emit = defineEmits<{ "update:open": [boolean] }>();

function fetch(lines: number): Promise<string[]> {
  return props.service ? serviceLogs(props.service.service, lines) : Promise.resolve([]);
}
</script>

<template>
  <LogTailDialog
    :open="open"
    :title="title"
    :source="service?.service ?? null"
    :fetch="fetch"
    testid="service-log"
    @update:open="emit('update:open', $event)"
  />
</template>
