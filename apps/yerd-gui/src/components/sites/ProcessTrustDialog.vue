<script setup lang="ts">
import { ShieldAlert } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import type { SiteProcessSpec } from "@/ipc/types";
import { kindLabel, modeLabel } from "@/lib/siteProcesses";

/** The user's answer: import the processes, apply the rest without them, or apply nothing. */
export type ProcessTrustChoice = "trust" | "skip" | "cancel";

/**
 * Asks before a `.yerd.toml` adds commands that Yerd will run as the user.
 * Every process is listed with its full command, wrapped and never
 * truncated, so what is confirmed is exactly what runs. Closing the dialog
 * any other way counts as Cancel.
 */
defineProps<{
  open: boolean;
  /** The `.yerd.toml` being applied. */
  file: string;
  processes: SiteProcessSpec[];
}>();

const emit = defineEmits<{ "update:open": [boolean]; decide: [choice: ProcessTrustChoice] }>();

function decide(choice: ProcessTrustChoice): void {
  emit("decide", choice);
  emit("update:open", false);
}

function onOpen(open: boolean): void {
  if (!open) decide("cancel");
}
</script>

<template>
  <DialogFrame :open="open" :title="$t('sites.processes.trust.title')" width="lg" @update:open="onOpen">
    <template #title>
      <ShieldAlert class="size-4 shrink-0 text-warning" aria-hidden="true" />
      <span class="truncate">{{ $t("sites.processes.trust.title") }}</span>
    </template>
    <i18n-t scope="global" keypath="sites.processes.trust.intro" tag="p" class="text-[13px] text-muted-foreground">
      <template #file><span class="break-all font-mono text-foreground">{{ file }}</span></template>
    </i18n-t>
    <ul class="mt-3 space-y-2.5" data-testid="trust-processes">
      <li
        v-for="p in processes"
        :key="p.name"
        class="rounded-lg border bg-background px-3.5 py-2.5"
        data-testid="trust-process"
      >
        <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-[12px] text-muted-foreground">
          <span class="font-mono text-[13px] font-semibold text-foreground">{{ p.name }}</span>
          <span>{{ kindLabel(p.kind) }}</span>
          <span aria-hidden="true">·</span>
          <span>{{ modeLabel(p.mode) }}</span>
          <span aria-hidden="true">·</span>
          <i18n-t scope="global" keypath="sites.processes.trust.inDir" tag="span" class="break-all">
            <template #dir><span class="font-mono">{{ p.cwd ?? $t("sites.processes.trust.siteRoot") }}</span></template>
          </i18n-t>
        </div>
        <pre
          class="mt-1.5 whitespace-pre-wrap break-all rounded-md bg-sidebar px-2.5 py-1.5 font-mono text-[12px] text-foreground"
          data-testid="trust-command"
        >{{ p.command }}</pre>
      </li>
    </ul>
    <template #footer-start>{{ $t("sites.processes.trust.asksAgain") }}</template>
    <template #footer>
      <Button variant="ghost" data-testid="trust-cancel" @click="decide('cancel')">{{ $t("common.cancel") }}</Button>
      <Button variant="outline" data-testid="trust-skip" @click="decide('skip')">
        {{ $t("sites.processes.trust.skip") }}
      </Button>
      <Button data-testid="trust-allow" @click="decide('trust')">{{ $t("sites.processes.trust.allow") }}</Button>
    </template>
  </DialogFrame>
</template>
