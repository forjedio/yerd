<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import Input from "@/components/ui/Input.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { useToast } from "@/composables/useToast";
import { IpcError, listDesktopApps, setDesktopApp } from "@/ipc/client";
import type { AppKind, DesktopApp } from "@/ipc/types";

/**
 * Linux "Choose app…": every installed application entry, filtered by name.
 * Picking one stores it as the editor or terminal (or `site`'s editor); the
 * host re-checks the id against its own listing before storing it.
 */
const props = defineProps<{ open: boolean; kind: AppKind; site: string | null }>();

const emit = defineEmits<{ "update:open": [boolean]; chosen: [] }>();

const { t } = useI18n();
const toast = useToast();
const apps = ref<DesktopApp[]>([]);
const loading = ref(false);
const saving = ref<string | null>(null);
const filter = ref("");

const shown = computed(() => {
  const needle = filter.value.trim().toLowerCase();
  return needle ? apps.value.filter((app) => app.name.toLowerCase().includes(needle)) : apps.value;
});

async function load(): Promise<void> {
  loading.value = true;
  try {
    apps.value = await listDesktopApps();
  } catch (e) {
    toast.error(t("externalApps.pickerLoadFailed"), (e as IpcError).message);
  } finally {
    loading.value = false;
  }
}

async function choose(app: DesktopApp): Promise<void> {
  saving.value = app.id;
  try {
    await setDesktopApp(props.kind, props.site, app.id);
    emit("chosen");
    emit("update:open", false);
  } catch (e) {
    toast.error(t("settings.externalApps.errors.choose"), (e as IpcError).message);
  } finally {
    saving.value = null;
  }
}

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    filter.value = "";
    void load();
  },
  { immediate: true },
);
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('externalApps.pickerTitle')"
    width="md"
    @update:open="emit('update:open', $event)"
  >
    <Input
      v-model="filter"
      :placeholder="$t('externalApps.pickerFilter')"
      :aria-label="$t('externalApps.pickerFilter')"
      data-testid="desktop-app-filter"
    />
    <div class="mt-3 h-[min(20rem,50vh)] overflow-y-auto rounded-lg border">
      <div v-if="loading" class="flex h-full items-center justify-center">
        <Spinner class="size-5" />
      </div>
      <p v-else-if="!shown.length" class="p-4 text-center text-[12.5px] text-muted-foreground">
        {{ $t("externalApps.pickerEmpty") }}
      </p>
      <ul v-else class="divide-y">
        <li v-for="app in shown" :key="app.id">
          <button
            type="button"
            class="flex w-full items-center gap-2 px-3 py-2 text-left text-[13px] hover:bg-muted disabled:opacity-50"
            :disabled="saving !== null"
            :data-desktop-app="app.id"
            @click="choose(app)"
          >
            <span class="min-w-0 flex-1 truncate">{{ app.name }}</span>
            <Spinner v-if="saving === app.id" class="size-4" />
          </button>
        </li>
      </ul>
    </div>
    <template #footer>
      <Button variant="outline" @click="emit('update:open', false)">{{ $t("common.close") }}</Button>
    </template>
  </DialogFrame>
</template>
