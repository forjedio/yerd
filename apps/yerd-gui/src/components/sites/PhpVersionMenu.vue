<script setup lang="ts">
import { Check } from "lucide-vue-next";
import { computed, type HTMLAttributes } from "vue";

import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { PhpVersion } from "@/ipc/types";
import { sitePhpChoices } from "@/lib/phpVersion";
import { cn } from "@/lib/utils";

/**
 * A site's PHP version pill that opens a menu of the installed versions.
 * Picking a different one emits `select`; the parent sends the request. The
 * trigger stops click propagation so it never also selects the row it sits in.
 * Fallthrough attributes (a `data-testid`) land on the trigger.
 */
defineOptions({ inheritAttrs: false });

const props = defineProps<{
  site: string;
  php: PhpVersion;
  versions: PhpVersion[];
  defaultPhp: PhpVersion;
  disabled?: boolean;
  /** Inside the keyboard-driven Sites list, where rows own focus. */
  inList?: boolean;
  class?: HTMLAttributes["class"];
}>();

const emit = defineEmits<{ select: [version: PhpVersion] }>();

const choices = computed(() => sitePhpChoices(props.php, props.versions));

function pick(version: PhpVersion): void {
  if (version !== props.php) emit("select", version);
}

/** In the list, keys on the pill drive only the menu, never the list's own shortcuts. */
function onTriggerKeydown(event: KeyboardEvent): void {
  if (props.inList) event.stopPropagation();
}
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child :disabled="disabled">
      <button
        type="button"
        :tabindex="inList ? -1 : undefined"
        :class="
          cn(
            'cursor-pointer transition-colors hover:ring-1 hover:ring-border focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-default disabled:opacity-60',
            props.class,
          )
        "
        :aria-label="$t('sites.phpMenu.label', { site, version: php })"
        :title="$t('sites.phpMenu.title')"
        data-testid="php-menu-trigger"
        v-bind="$attrs"
        @click.stop
        @keydown="onTriggerKeydown"
      >
        {{ php }}
      </button>
    </DropdownMenuTrigger>
    <DropdownMenuContent align="end" class="min-w-[9rem]" @click.stop>
      <DropdownMenuItem
        v-for="v in choices"
        :key="v"
        :data-php="v"
        @select="pick(v)"
      >
        <Check :class="v === php ? 'size-4' : 'size-4 opacity-0'" />
        <span class="font-mono">PHP {{ v }}</span>
        <span v-if="v === defaultPhp" class="ml-auto pl-3 text-[11px] text-faint">
          {{ $t("sites.phpMenu.default") }}
        </span>
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
