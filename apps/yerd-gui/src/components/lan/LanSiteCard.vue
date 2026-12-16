<script setup lang="ts">
import { Copy, ExternalLink, TriangleAlert, X } from "lucide-vue-next";
import { computed } from "vue";

import Button from "@/components/ui/Button.vue";
import QrCode from "@/components/ui/QrCode.vue";
import Spinner from "@/components/ui/Spinner.vue";
import { CARD } from "@/components/ui/styles";
import { useTld } from "@/composables/useTld";
import type { LanSite } from "@/ipc/types";
import { lanSiteState, warningText } from "@/lib/lan";
import { cn } from "@/lib/utils";

/**
 * One site open on the LAN: its URL with a QR code while it is served,
 * otherwise why it isn't, then any warnings about it working on another
 * device. Used by the LAN page and the site menu's "Open on LAN" dialog.
 */
const props = defineProps<{
  site: LanSite;
  /** True while this site is being closed. */
  closing?: boolean;
  disabled?: boolean;
}>();

const emit = defineEmits<{
  copy: [url: string];
  open: [url: string];
  close: [site: string];
}>();

const state = computed(() => lanSiteState(props.site));
const tld = useTld();

const TOOL = "h-8 gap-1.5 px-3 text-[13px] font-semibold";
</script>

<template>
  <div :class="cn(CARD, 'flex gap-5 p-5')" :data-lan-site="site.site">
    <QrCode v-if="state === 'serving' && site.url" :text="site.url" class="size-32" />
    <div class="flex min-w-0 flex-1 flex-col">
      <div class="flex items-start gap-3">
        <div class="min-w-0 flex-1">
          <p class="truncate text-[15px] font-semibold">{{ site.site }}</p>
          <p
            v-if="state === 'serving'"
            class="mt-1 truncate font-mono text-[13px]"
            data-testid="lan-url"
          >
            {{ site.url }}
          </p>
          <p v-else class="mt-1 text-[13px] text-muted-foreground" data-testid="lan-idle">
            {{
              state === "unbound"
                ? $t("lan.unbound", { port: site.port })
                : $t("lan.waiting", { port: site.port })
            }}
          </p>
        </div>
        <Button
          variant="outline"
          :class="TOOL"
          :disabled="disabled || closing"
          data-action="close"
          @click="emit('close', site.site)"
        >
          <Spinner v-if="closing" class="size-4" />
          <X v-else />
          {{ $t("lan.stop") }}
        </Button>
      </div>

      <div v-if="state === 'serving' && site.url" class="mt-3 flex flex-wrap items-center gap-2">
        <Button variant="outline" :class="TOOL" data-action="copy" @click="emit('copy', site.url)">
          <Copy /> {{ $t("common.copy") }}
        </Button>
        <Button variant="outline" :class="TOOL" data-action="open" @click="emit('open', site.url)">
          <ExternalLink /> {{ $t("common.open") }}
        </Button>
        <span class="text-xs text-faint">{{ $t("lan.scanHint") }}</span>
      </div>

      <ul v-if="site.warnings?.length" class="mt-3 flex flex-col gap-1.5" data-testid="lan-warnings">
        <li
          v-for="(w, i) in site.warnings"
          :key="i"
          class="flex items-start gap-2 text-xs leading-relaxed text-warning"
        >
          <TriangleAlert class="mt-px size-3.5 shrink-0" aria-hidden="true" />
          <span>{{ warningText(w, tld) }}</span>
        </li>
      </ul>
    </div>
  </div>
</template>
