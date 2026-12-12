<script setup lang="ts">
import { nextTick, ref } from "vue";
import { useI18n } from "vue-i18n";
import { TriangleAlert } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { useToast } from "@/composables/useToast";
import { IpcError, setWebToolDomain } from "@/ipc/client";
import type { ToolStatus } from "@/ipc/types";

/**
 * The domain an installed web tool (Adminer) answers on, on its Tooling row: the
 * full domain, a warning when a site or proxy claims it (that claim wins), and
 * a Change button that swaps in an input. Saving moves the tool through the
 * daemon and emits `changed` so the view re-lists; a refusal toasts the
 * daemon's reason and keeps the input open. While the view is `locked` (an
 * install or uninstall runs) Save, including Enter in the input, does nothing
 * and the draft stays open.
 */
const props = defineProps<{
  tool: ToolStatus;
  locked: boolean;
}>();

const emit = defineEmits<{ changed: [] }>();

const { t } = useI18n();
const toast = useToast();

const editing = ref(false);
const draft = ref("");
const saving = ref(false);
const input = ref<InstanceType<typeof Input> | null>(null);

async function edit(): Promise<void> {
  draft.value = props.tool.web_tool?.domain ?? "";
  editing.value = true;
  await nextTick();
  input.value?.focus();
}

function cancel(): void {
  editing.value = false;
}

async function save(): Promise<void> {
  const domain = draft.value.trim();
  if (!domain || saving.value || props.locked) return;
  saving.value = true;
  try {
    await setWebToolDomain(props.tool.id, domain);
    editing.value = false;
    emit("changed");
  } catch (e) {
    toast.error(t("tooling.webTool.saveFailed"), (e as IpcError).message);
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div v-if="tool.web_tool" class="mt-1.5 text-xs" :data-testid="`web-tool-domain-${tool.id}`">
    <div v-if="editing" class="flex items-center gap-2">
      <Input
        ref="input"
        v-model="draft"
        :aria-label="$t('tooling.webTool.domainLabel', { name: tool.display_name })"
        class="h-7 max-w-[240px] font-mono text-xs"
        :disabled="saving"
        @keydown.enter="save"
        @keydown.esc.stop="cancel"
      />
      <Button size="sm" :disabled="saving || locked || !draft.trim()" @click="save">
        <Spinner v-if="saving" class="size-4" /> {{ $t("common.save") }}
      </Button>
      <Button variant="ghost" size="sm" :disabled="saving" @click="cancel">{{ $t("common.cancel") }}</Button>
    </div>
    <div v-else class="flex items-center gap-2">
      <span class="text-muted-foreground">{{ $t("tooling.webTool.domain") }}</span>
      <code class="font-mono" data-testid="web-tool-fqdn">{{ tool.web_tool.domain }}</code>
      <Button variant="ghost" size="sm" class="h-6 px-2 text-xs" :disabled="locked" @click="edit">
        {{ $t("tooling.webTool.change") }}
      </Button>
    </div>
    <p
      v-if="tool.web_tool.conflict"
      class="mt-1 flex items-center gap-1.5 text-warning"
      data-testid="web-tool-conflict"
    >
      <TriangleAlert class="size-3.5 shrink-0" aria-hidden="true" />
      {{ $t("tooling.webTool.inUse", { domain: tool.web_tool.domain, owner: tool.web_tool.conflict }) }}
    </p>
  </div>
</template>
