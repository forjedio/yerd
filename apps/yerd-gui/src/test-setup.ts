/**
 * Vitest setup: install the i18n plugin on every mounted component so `$t`
 * resolves, rendering in English (the default) unless a spec switches it.
 */
import { config } from "@vue/test-utils";

import { i18n } from "@/i18n";

config.global.plugins.push(i18n);
