<script setup lang="ts">
import { Copy, FolderOpen } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Input from "@/components/ui/Input.vue";
import Modal from "@/components/ui/Modal.vue";
import { useToast } from "@/composables/useToast";
import { IpcError, pickDirectory } from "@/ipc/client";
import type { SiteEntry } from "@/ipc/types";
import { copyWithToast } from "@/lib/toastActions";

/**
 * Change a site's served web root, relative to the site folder. An empty field
 * resets it to auto-detection. The edit buffer resets every time the dialog
 * opens, so an unsaved edit never carries across to the next open or site.
 */
const props = defineProps<{
  open: boolean;
  site: SiteEntry;
  busy?: boolean;
}>();

const emit = defineEmits<{
  "update:open": [boolean];
  changeWebRoot: [site: SiteEntry, path: string];
}>();

const { t } = useI18n();
const toast = useToast();
const webRoot = ref("");
const changed = computed(() => !props.busy && webRoot.value.trim() !== (props.site.web_subpath ?? ""));

watch(
  [() => props.open, () => props.site.name],
  () => {
    webRoot.value = props.site.web_subpath ?? "";
  },
  { immediate: true },
);

function relativeWebRoot(siteRoot: string, selectedDirectory: string): string | null {
  const root = siteRoot.replace(/[\\/]+$/, "").replace(/[\\]/g, "/");
  const selected = selectedDirectory.replace(/[\\]/g, "/");
  if (root === "/") return selected.startsWith("/") ? selected.slice(1) : null;
  if (selected === root) return "";
  return selected.startsWith(`${root}/`) ? selected.slice(root.length + 1) : null;
}

async function chooseWebRoot(): Promise<void> {
  try {
    const directory = await pickDirectory(props.site.document_root);
    if (!directory) return;
    const relative = relativeWebRoot(props.site.document_root, directory);
    if (relative === null) {
      toast.error(t("sites.webRoot.invalid"), t("sites.webRoot.invalidDetail"));
      return;
    }
    webRoot.value = relative;
  } catch (error) {
    toast.error(t("sites.webRoot.chooseFailed"), (error as IpcError).message);
  }
}

async function copyWebRoot(): Promise<void> {
  await copyWithToast(
    webRoot.value,
    { title: t("sites.webRoot.copied") },
    t("sites.webRoot.copyFailed"),
  );
}

function save(close: () => void): void {
  emit("changeWebRoot", props.site, webRoot.value.trim());
  close();
}
</script>

<template>
  <Modal :open="open" :title="$t('sites.webRoot.title')" @update:open="emit('update:open', $event)">
    <label class="block text-sm font-medium" for="site-web-root">{{ $t("sites.webRoot.label") }}</label>
    <div class="mt-1.5 flex gap-2">
      <Input
        id="site-web-root"
        v-model="webRoot"
        class="h-8 min-w-0 font-mono"
        :disabled="busy"
        placeholder="public"
        :aria-label="$t('sites.webRoot.inputLabel')"
        @keydown.enter="changed && save(() => emit('update:open', false))"
      />
      <Button
        variant="outline"
        :disabled="busy"
        :aria-label="$t('sites.webRoot.choose')"
        @click="chooseWebRoot"
      >
        <FolderOpen class="size-4" />
      </Button>
      <Button
        variant="outline"
        :disabled="busy"
        :aria-label="$t('sites.webRoot.copy')"
        :title="$t('sites.webRoot.copy')"
        @click="copyWebRoot"
      >
        <Copy class="size-4" />
      </Button>
    </div>
    <InfoBanner class="mt-3">
      <i18n-t scope="global" keypath="sites.webRoot.explainer" tag="span">
        <template #example><code class="font-mono">public</code></template>
      </i18n-t>
    </InfoBanner>
    <template #footer="{ close }">
      <Button variant="ghost" @click="close">{{ $t("common.cancel") }}</Button>
      <Button
        :disabled="!changed"
        @click="save(close)"
      >
        {{ $t("common.save") }}
      </Button>
    </template>
  </Modal>
</template>
