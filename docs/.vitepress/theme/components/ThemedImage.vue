<script setup lang="ts">
import { useData } from 'vitepress'
import { openLightbox } from '../composables/lightbox'
import { localizedImage, useThemeStrings } from '../i18n'

// Renders both the light and dark screenshot; custom.css hides the off-theme
// one via the `.dark` class VitePress sets on <html> before paint, so there's
// no flash on load or on theme switch. Clicking opens it in the global lightbox.
// Localised pages show the locale's variant when one exists (see i18n.ts).
// `width` caps the displayed width in CSS pixels, for narrow shots such as the
// tray panel that would otherwise stretch to the full column.
const props = defineProps<{ light: string; dark: string; alt?: string; width?: number | string }>();
const { localeIndex } = useData()
const s = useThemeStrings()

function open(): void {
  openLightbox({ light: props.light, dark: props.dark, alt: props.alt })
}
</script>

<template>
  <button
    type="button"
    class="themed-img-button"
    :style="width ? { maxWidth: `${width}px` } : undefined"
    :aria-label="alt ? s.enlarge(alt) : s.enlargeScreenshot"
    @click="open"
  >
    <img :src="localizedImage(light, localeIndex)" :alt="alt" loading="lazy" class="themed-img themed-img--light" />
    <img :src="localizedImage(dark, localeIndex)" :alt="alt" loading="lazy" class="themed-img themed-img--dark" />
  </button>
</template>
