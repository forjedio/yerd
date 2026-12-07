<script setup lang="ts">
import { useData } from 'vitepress'
import { openLightbox } from '../../composables/lightbox'
import { localizedImage, useThemeStrings } from '../../i18n'
import type { PropType } from 'vue'
import type { Shot } from './types'

// A framed light/dark screenshot that opens in the global lightbox.
const props = defineProps({
  shot: { type: Object as PropType<Shot>, required: true },
  eager: { type: Boolean, default: false },
})

const { localeIndex } = useData()
const s = useThemeStrings()

function open(): void {
  openLightbox(props.shot)
}
</script>

<template>
  <button
    type="button"
    class="y-rel-shot"
    :aria-label="s.enlarge(shot.alt)"
    @click="open"
  >
    <img
      class="themed-img--light"
      :src="localizedImage(shot.light, localeIndex)"
      :alt="shot.alt"
      :loading="eager ? 'eager' : 'lazy'"
    />
    <img
      class="themed-img--dark"
      :src="localizedImage(shot.dark, localeIndex)"
      :alt="shot.alt"
      :loading="eager ? 'eager' : 'lazy'"
    />
  </button>
</template>
