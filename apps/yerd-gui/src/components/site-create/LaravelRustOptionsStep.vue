<script setup lang="ts">
import { computed } from "vue";

import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import { LARAVEL_RUST_DATABASE_LABELS } from "@/composables/useLaravelRustStarter";
import type { LaravelRustDatabase } from "@/ipc/types";

/** What this step reads from the Laravel Rust or Laravel Go starter. */
interface LaravelAppOptions {
  label: string;
  form: { database: LaravelRustDatabase };
  optionsValid: boolean;
  commands: string[];
  note: string;
}

/**
 * Step 2 of New site for Laravel Rust and Laravel Go: the database choice and
 * the "What Yerd will do" strip previewing the commands the job runs.
 */
const props = defineProps<{ starter: LaravelAppOptions }>();

const DATABASE_OPTIONS = (Object.keys(LARAVEL_RUST_DATABASE_LABELS) as LaravelRustDatabase[]).map(
  (d) => ({ value: d, label: LARAVEL_RUST_DATABASE_LABELS[d] }),
);

const usesService = computed(() => props.starter.form.database !== "sqlite");

function setDatabase(v: string): void {
  props.starter.form.database = v as LaravelRustDatabase;
}
</script>

<template>
  <div>
    <div class="divide-y rounded-[10px] border bg-background">
      <div class="flex min-h-[52px] items-center justify-between gap-4 px-3.5 py-2">
        <div class="min-w-0">
          <p class="text-[13px] font-semibold">{{ $t("siteCreate.laravel.database") }}</p>
          <p v-if="usesService" class="text-[11px] text-faint" data-testid="ns-lr-db-note">
            {{
              $t("siteCreate.app.dbServiceNote", {
                db: LARAVEL_RUST_DATABASE_LABELS[starter.form.database],
              })
            }}
          </p>
          <p v-else class="text-[11px] text-faint">{{ $t("siteCreate.app.dbFileNote") }}</p>
        </div>
        <SegmentedControl
          :model-value="starter.form.database"
          :options="DATABASE_OPTIONS"
          variant="plain"
          :aria-label="$t('siteCreate.laravel.database')"
          @update:model-value="setDatabase"
        />
      </div>
    </div>

    <p v-if="!starter.optionsValid" class="mt-3 text-xs text-destructive" data-testid="ns-lr-name">
      {{ $t("siteCreate.app.nameRule", { label: starter.label }) }}
    </p>

    <div class="mt-4 rounded-[10px] border bg-background px-3.5 py-3" data-testid="ns-command">
      <p class="text-[10px] font-semibold uppercase tracking-[0.6px] text-faint">{{ $t("siteCreate.laravel.whatYerdWillDo") }}</p>
      <p
        v-for="(cmd, i) in starter.commands"
        :key="cmd"
        :class="['break-words font-mono text-[12.5px]', i === 0 ? 'mt-1.5' : 'mt-1']"
      >
        {{ cmd }}
      </p>
      <p v-if="starter.note" class="mt-1.5 text-xs text-muted-foreground">{{ starter.note }}</p>
    </div>
  </div>
</template>
