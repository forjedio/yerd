<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import Modal from "@/components/ui/Modal.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { isUnderTld, validateDomainShape } from "@/lib/domainValidation";
import { normalizeDomain } from "@/lib/sites";

/**
 * Add a domain to a site or proxy, or edit one (`editing` set). The field
 * resets every time the dialog opens. The daemon is authoritative, so the
 * wrong-TLD notice never blocks Save; only a malformed shape does, or turning
 * the primary into a wildcard (the primary must be an exact domain). An edit
 * that only changes case or a trailing dot is no change, since the daemon
 * normalizes both away.
 */
const props = defineProps<{
  open: boolean;
  name: string;
  tld: string;
  /** The domain being edited, or null to add a new one. */
  editing: string | null;
  /** Whether `editing` is the primary domain. */
  editingPrimary?: boolean;
  isWordpress?: boolean;
  busy?: boolean;
}>();

const emit = defineEmits<{ "update:open": [boolean]; submit: [domain: string] }>();

const { t } = useI18n();
const value = ref("");

watch(
  () => props.open,
  (open) => {
    if (open) value.value = props.editing ?? "";
  },
  { immediate: true },
);

const trimmed = computed(() => value.value.trim());
const shapeError = computed(() => {
  if (trimmed.value === "") return null;
  const shape = validateDomainShape(trimmed.value);
  if (shape) return shape;
  if (props.editingPrimary && trimmed.value.startsWith("*.")) {
    return t("sites.domainDialog.primaryWildcard");
  }
  return null;
});
const unchanged = computed(
  () => props.editing !== null && normalizeDomain(trimmed.value) === normalizeDomain(props.editing),
);
const tldHint = computed(() =>
  trimmed.value !== "" && shapeError.value === null && !isUnderTld(trimmed.value, props.tld)
    ? t("sites.domainDialog.tldHint", { tld: props.tld })
    : null,
);
const canSave = computed(
  () =>
    !props.busy &&
    trimmed.value !== "" &&
    shapeError.value === null &&
    !unchanged.value,
);

function save(): void {
  if (canSave.value) emit("submit", trimmed.value);
}
</script>

<template>
  <Modal
    :open="open"
    :title="editing ? $t('sites.domains.edit') : $t('sites.domains.add')"
    @update:open="emit('update:open', $event)"
  >
    <label for="add-domain" class="block text-sm font-medium">{{ $t("sites.domainDialog.domain") }}</label>
    <Input
      id="add-domain"
      v-model="value"
      class="mt-1.5 h-8 font-mono"
      :placeholder="`api.${name}.${tld}`"
      :disabled="busy"
      @keydown.enter="save"
    />
    <InfoBanner v-if="shapeError" variant="destructive" class="mt-3">
      {{ shapeError }}
    </InfoBanner>
    <InfoBanner v-else-if="tldHint" variant="warning" class="mt-3">
      {{ tldHint }}
    </InfoBanner>
    <InfoBanner v-else class="mt-3">
      <i18n-t scope="global" keypath="sites.domainDialog.explainer" tag="span">
        <template #exact><code class="font-mono">api.{{ name }}.{{ tld }}</code></template>
        <template #wildcard><code class="font-mono">*.{{ name }}.{{ tld }}</code></template>
      </i18n-t>
    </InfoBanner>
    <InfoBanner v-if="editingPrimary && isWordpress" class="mt-3">
      {{ $t("sites.domainDialog.wordpressPrimary") }}
    </InfoBanner>
    <template #footer="{ close }">
      <Button variant="ghost" :disabled="busy" @click="close">{{ $t("common.cancel") }}</Button>
      <Button :disabled="!canSave" @click="save">
        <Spinner v-if="busy" class="size-4" />
        {{ editing ? $t("common.save") : $t("sites.domains.add") }}
      </Button>
    </template>
  </Modal>
</template>
