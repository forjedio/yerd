<script setup lang="ts">
import { ShieldAlert } from "lucide-vue-next";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import type { SiteProcessSpec } from "@/ipc/types";
import { KIND_LABELS, MODE_LABELS } from "@/lib/siteProcesses";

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
  <DialogFrame :open="open" title="Allow these commands to run?" width="lg" @update:open="onOpen">
    <template #title>
      <ShieldAlert class="size-4 shrink-0 text-warning" aria-hidden="true" />
      <span class="truncate">Allow these commands to run?</span>
    </template>
    <p class="text-[13px] text-muted-foreground">
      <span class="break-all font-mono text-foreground">{{ file }}</span>
      defines processes that Yerd runs as you for this site. Only allow them if you trust this
      project.
    </p>
    <ul class="mt-3 space-y-2.5" data-testid="trust-processes">
      <li
        v-for="p in processes"
        :key="p.name"
        class="rounded-lg border bg-background px-3.5 py-2.5"
        data-testid="trust-process"
      >
        <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-[12px] text-muted-foreground">
          <span class="font-mono text-[13px] font-semibold text-foreground">{{ p.name }}</span>
          <span>{{ KIND_LABELS[p.kind] }}</span>
          <span aria-hidden="true">·</span>
          <span>{{ MODE_LABELS[p.mode] }}</span>
          <span aria-hidden="true">·</span>
          <span class="break-all">in <span class="font-mono">{{ p.cwd ?? "site root" }}</span></span>
        </div>
        <pre
          class="mt-1.5 whitespace-pre-wrap break-all rounded-md bg-sidebar px-2.5 py-1.5 font-mono text-[12px] text-foreground"
          data-testid="trust-command"
        >{{ p.command }}</pre>
      </li>
    </ul>
    <template #footer-start>A changed command asks again.</template>
    <template #footer>
      <Button variant="ghost" data-testid="trust-cancel" @click="decide('cancel')">Cancel</Button>
      <Button variant="outline" data-testid="trust-skip" @click="decide('skip')">
        Apply without processes
      </Button>
      <Button data-testid="trust-allow" @click="decide('trust')">Allow and apply</Button>
    </template>
  </DialogFrame>
</template>
