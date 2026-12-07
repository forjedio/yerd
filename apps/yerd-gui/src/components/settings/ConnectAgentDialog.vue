<script setup lang="ts">
import { Copy } from "lucide-vue-next";
import { useI18n } from "vue-i18n";

import Button from "@/components/ui/Button.vue";
import DialogFrame from "@/components/ui/DialogFrame.vue";
import InfoBanner from "@/components/ui/InfoBanner.vue";
import { copyWithToast } from "@/lib/toastActions";

/**
 * The registration snippets for Yerd's MCP server, opened from the AI agents
 * row while it is on. Registering points the agent at the `yerd` binary by
 * name, so when that can't resolve yet (`needsCliPath`, macOS without the
 * Terminal CLI shim) it shows only the note to install it first.
 */
defineProps<{ open: boolean; needsCliPath: boolean }>();

const emit = defineEmits<{ "update:open": [boolean] }>();

const { t } = useI18n();

const MCP_CLAUDE_SNIPPET = "claude mcp add --scope user yerd -- yerd mcp";
const MCP_JSON_SNIPPET = JSON.stringify(
  { mcpServers: { yerd: { command: "yerd", args: ["mcp"] } } },
  null,
  2,
);

async function copyMcpSnippet(snippet: string, title: string): Promise<void> {
  await copyWithToast(snippet, { title });
}
</script>

<template>
  <DialogFrame
    :open="open"
    :title="$t('settings.agents.title')"
    width="lg"
    @update:open="emit('update:open', $event)"
  >
    <p class="text-[13px] text-muted-foreground">
      {{ $t("settings.agents.intro") }}
    </p>

    <InfoBanner v-if="needsCliPath" class="mt-4" data-testid="mcp-needs-cli">
      <i18n-t scope="global" keypath="settings.agents.needsCli" tag="span">
        <template #command><code>yerd</code></template>
      </i18n-t>
    </InfoBanner>

    <template v-else>
      <p class="mt-4 text-[13.5px] font-semibold">Claude Code</p>
      <p class="mt-0.5 text-[12.5px] text-muted-foreground">{{ $t("settings.agents.runInTerminal") }}</p>
      <div class="relative mt-2 rounded-lg border bg-sidebar p-3.5 pr-12 font-mono text-xs">
        <code data-testid="mcp-command" class="break-all">{{ MCP_CLAUDE_SNIPPET }}</code>
        <Button
          variant="outline"
          size="icon"
          class="absolute right-2 top-2 size-7"
          :aria-label="$t('settings.agents.copyCommand')"
          @click="copyMcpSnippet(MCP_CLAUDE_SNIPPET, t('settings.agents.commandCopied'))"
        >
          <Copy />
        </Button>
      </div>

      <p class="mt-4 text-[13.5px] font-semibold">{{ $t("settings.agents.otherAgents") }}</p>
      <p class="mt-0.5 text-[12.5px] text-muted-foreground">{{ $t("settings.agents.addToConfig") }}</p>
      <div class="relative mt-2 rounded-lg border bg-sidebar p-3.5 pr-12">
        <pre
          data-testid="mcp-config"
          class="overflow-x-auto font-mono text-xs"
        ><code>{{ MCP_JSON_SNIPPET }}</code></pre>
        <Button
          variant="outline"
          size="icon"
          class="absolute right-2 top-2 size-7"
          :aria-label="$t('settings.agents.copyConfig')"
          @click="copyMcpSnippet(MCP_JSON_SNIPPET, t('settings.agents.configCopied'))"
        >
          <Copy />
        </Button>
      </div>
    </template>

    <template #footer>
      <Button @click="emit('update:open', false)">{{ $t("common.done") }}</Button>
    </template>
  </DialogFrame>
</template>
