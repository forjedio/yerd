<script setup lang="ts">
import { Trash2 } from "lucide-vue-next";
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import Spinner from "@/components/ui/Spinner.vue";
import Switch from "@/components/ui/Switch.vue";
import { useToast } from "@/composables/useToast";
import { IpcError, worktreeRemove } from "@/ipc/client";
import type { SiteEntry, WorktreeDatabaseOutcome } from "@/ipc/types";
import { tildify } from "@/lib/sites";
import { siteHost } from "@/lib/siteUrl";

/**
 * Removes a worktree Yerd created. Uncommitted changes and its database are
 * both kept unless the user says otherwise, and a refusal (uncommitted changes,
 * a locked worktree) is shown here so the choice can be changed.
 */
const props = defineProps<{
  open: boolean;
  /** The worktree's site. */
  site: SiteEntry | null;
  tld: string;
  home: string | null;
}>();

const emit = defineEmits<{ "update:open": [boolean]; removed: [] }>();

const { t } = useI18n();
const toast = useToast();

const discard = ref(false);
const dropDatabase = ref(false);
const removing = ref(false);
const error = ref<string | null>(null);

const database = computed(() => props.site?.worktree?.database ?? null);

watch(
  () => props.open,
  (open) => {
    if (!open) return;
    discard.value = false;
    dropDatabase.value = false;
    error.value = null;
  },
);

function databaseDetail(outcome: WorktreeDatabaseOutcome): string | undefined {
  if (outcome.outcome === "kept") {
    return t("sites.worktree.databaseKept", { database: outcome.database.name });
  }
  if (outcome.outcome === "dropped") {
    return t("sites.worktree.databaseDropped", { database: outcome.database.name });
  }
  return undefined;
}

async function remove(): Promise<void> {
  const site = props.site;
  if (!site || removing.value) return;
  removing.value = true;
  error.value = null;
  try {
    const result = await worktreeRemove(
      site.document_root,
      discard.value,
      database.value !== null && dropDatabase.value,
    );
    const title = t("sites.worktree.removed", { domain: siteHost(site, props.tld) });
    const detail = databaseDetail(result.database);
    if (result.warnings?.length) {
      toast.info(title, [detail, ...result.warnings].filter(Boolean).join("\n"), 10000);
    } else {
      toast.success(title, detail);
    }
    emit("removed");
    emit("update:open", false);
  } catch (e) {
    error.value = (e as IpcError).message;
  } finally {
    removing.value = false;
  }
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('sites.worktree.removeTitle', { domain: site ? siteHost(site, tld) : '' })"
    width="md"
    :locked="removing"
    @update:open="emit('update:open', $event)"
  >
    <InfoBanner v-if="error" variant="destructive" class="mb-4" data-testid="worktree-remove-error">
      {{ error }}
    </InfoBanner>

    <p class="text-[13px] leading-relaxed text-muted-foreground">
      <i18n-t scope="global" keypath="sites.worktree.removeBody" tag="span">
        <template #path>
          <span class="font-mono [overflow-wrap:anywhere]">{{ site ? tildify(site.document_root, home) : "" }}</span>
        </template>
        <template #branch>
          <span class="font-mono">{{ site?.worktree?.branch }}</span>
        </template>
      </i18n-t>
    </p>
    <p class="mt-2 text-[13px] leading-relaxed text-muted-foreground" data-testid="worktree-sqlite-note">
      {{ $t("sites.worktree.removeSqlite") }}
    </p>

    <div class="mt-4 divide-y rounded-[10px] border">
      <div class="flex items-center justify-between gap-4 px-4 py-3">
        <span class="text-[13px] font-medium">{{ $t("sites.worktree.discard") }}</span>
        <Switch
          v-model="discard"
          :disabled="removing"
          :aria-label="$t('sites.worktree.discard')"
          data-testid="worktree-discard"
        />
      </div>
      <div v-if="database" class="flex items-center justify-between gap-4 px-4 py-3">
        <i18n-t scope="global" keypath="sites.worktree.drop" tag="span" class="text-[13px] font-medium">
          <template #database><span class="font-mono [overflow-wrap:anywhere]">{{ database.name }}</span></template>
        </i18n-t>
        <Switch
          v-model="dropDatabase"
          :disabled="removing"
          :aria-label="$t('sites.worktree.dropLabel')"
          data-testid="worktree-drop"
        />
      </div>
    </div>

    <template #footer>
      <Button variant="outline" :disabled="removing" @click="emit('update:open', false)">
        {{ $t("common.cancel") }}
      </Button>
      <Button variant="destructive" :disabled="removing" data-testid="worktree-remove" @click="remove">
        <Spinner v-if="removing" class="size-4" />
        <Trash2 v-else />
        {{ $t("sites.worktree.remove") }}
      </Button>
    </template>
  </DialogFrame>
</template>
