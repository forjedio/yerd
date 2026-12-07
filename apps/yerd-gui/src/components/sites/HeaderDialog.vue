<script setup lang="ts">
import { computed, ref, watch } from "vue";

import Button from "@/components/ui/Button.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import Modal from "@/components/ui/Modal.vue";
import Spinner from "@/components/ui/Spinner.vue";
import type { ResponseHeaderEntry } from "@/ipc/types";

/**
 * Add a response header to a site or whole-host proxy, or edit one (`editing` set). The fields
 * reset every time the dialog opens. The daemon validates names and values, so
 * the only client-side gate is that both are filled and something changed.
 */
const props = defineProps<{
  open: boolean;
  /** The header being edited, or null to add a new one. */
  editing: ResponseHeaderEntry | null;
  busy?: boolean;
  /** The header belongs to a whole-host proxy, which changes the banner copy. */
  proxy?: boolean;
}>();

const emit = defineEmits<{ "update:open": [boolean]; submit: [name: string, value: string] }>();

const name = ref("");
const value = ref("");

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    name.value = props.editing?.name ?? "";
    value.value = props.editing?.value ?? "";
  },
  { immediate: true },
);

const canSave = computed(() => {
  const n = name.value.trim();
  const v = value.value.trim();
  if (props.busy || n === "" || v === "") return false;
  return !props.editing || n !== props.editing.name || v !== props.editing.value;
});

function save(): void {
  if (canSave.value) emit("submit", name.value.trim(), value.value.trim());
}
</script>

<template>
  <Modal
    :open="open"
    :title="editing ? $t('sites.headerDialog.editTitle') : $t('sites.headerDialog.addTitle')"
    @update:open="emit('update:open', $event)"
  >
    <label for="header-name" class="block text-sm font-medium">{{ $t("sites.headerDialog.name") }}</label>
    <Input
      id="header-name"
      v-model="name"
      class="mt-1.5 h-8 font-mono"
      placeholder="Access-Control-Allow-Origin"
      :disabled="busy"
      @keydown.enter="save"
    />
    <label for="header-value" class="mt-3 block text-sm font-medium">{{ $t("sites.headerDialog.value") }}</label>
    <Input
      id="header-value"
      v-model="value"
      class="mt-1.5 h-8 font-mono"
      placeholder="https://app.test"
      :disabled="busy"
      @keydown.enter="save"
    />
    <InfoBanner v-if="proxy" class="mt-3">
      {{ $t("sites.headerDialog.proxyHint") }}
    </InfoBanner>
    <InfoBanner v-else class="mt-3">
      {{ $t("sites.headerDialog.siteHint") }}
    </InfoBanner>
    <template #footer="{ close }">
      <Button variant="ghost" :disabled="busy" @click="close">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canSave" @click="save">
        <Spinner v-if="busy" class="size-4" />
        {{ editing ? $t("common.save") : $t("sites.headers.add") }}
      </Button>
    </template>
  </Modal>
</template>
