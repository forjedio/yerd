<script setup lang="ts">
import { computed } from 'vue'
import { useThemeStrings } from '../../i18n'
import { parseCell, type Cell } from './cells'

// One cell of a comparison table. Yerd's column (`primary`) gets a solid brand
// badge; every other column gets a thin, muted stroke, so a row where both
// tools say "yes" still reads with Yerd in front.
const props = defineProps<{ value: Cell; primary?: boolean }>()

const cell = computed(() => parseCell(props.value))
const s = useThemeStrings()
const label = computed(
  () =>
    ({ yes: s.value.markYes, no: s.value.markNo, partial: s.value.markPartly, text: '' })[
      cell.value.mark
    ],
)
</script>

<template>
  <span class="y-mark" :class="[`y-mark--${cell.mark}`, { 'is-primary': primary }]">
    <span v-if="cell.mark !== 'text'" class="y-mark__glyph" role="img" :aria-label="label">
      <svg v-if="cell.mark === 'yes'" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M6 12.5l4 4 8-9" />
      </svg>
      <svg v-else-if="cell.mark === 'partial'" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M7 12h10" />
      </svg>
      <svg v-else viewBox="0 0 24 24" aria-hidden="true">
        <path d="M8 8l8 8M16 8l-8 8" />
      </svg>
    </span>
    <span v-if="cell.note" class="y-mark__note">{{ cell.note }}</span>
  </span>
</template>
