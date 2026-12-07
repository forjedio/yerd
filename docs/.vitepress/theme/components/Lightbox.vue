<script setup lang="ts">
import { onMounted, onUnmounted, watch } from 'vue'
import { useData } from 'vitepress'
import { closeLightbox, lightboxImage } from '../composables/lightbox'
import { localizedImage, useThemeStrings } from '../i18n'

// Full-screen image viewer. Renders both theme images (custom.css hides the
// off-theme one, same as <ThemedImage>). Close on backdrop click, the × button,
// or Escape; body scroll is locked while open. Callers pass English paths and
// the locale's variant is swapped in here, as in <ThemedImage>.
const { localeIndex } = useData()
const s = useThemeStrings()

function onKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape') closeLightbox()
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
  document.documentElement.style.overflow = ''
})

watch(lightboxImage, (img) => {
  if (typeof document !== 'undefined') {
    document.documentElement.style.overflow = img ? 'hidden' : ''
  }
})
</script>

<template>
  <ClientOnly>
    <Teleport to="body">
      <Transition name="lightbox-fade">
        <div
          v-if="lightboxImage"
          class="lightbox"
          role="dialog"
          aria-modal="true"
          @click="closeLightbox"
        >
          <button class="lightbox__close" :aria-label="s.close" @click.stop="closeLightbox">
            &times;
          </button>
          <img
            :src="localizedImage(lightboxImage.light, localeIndex)"
            :alt="lightboxImage.alt"
            class="lightbox__img themed-img--light"
            @click.stop
          />
          <img
            :src="localizedImage(lightboxImage.dark, localeIndex)"
            :alt="lightboxImage.alt"
            class="lightbox__img themed-img--dark"
            @click.stop
          />
        </div>
      </Transition>
    </Teleport>
  </ClientOnly>
</template>
