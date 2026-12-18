<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useData, useRoute, withBase } from 'vitepress'
import { STRINGS } from '../i18n'

// Offers French, Spanish, Dutch, German or Simplified Chinese readers the page
// they are on in their language, keyed on the browser's first language. Chinese
// follows the app's rule: only a bare `zh` or a Simplified script or region tag. It never redirects, renders
// nothing on the server, and stays away once the reader picks a language or
// dismisses it (the choice is kept in localStorage).
const STORAGE_KEY = 'yerd.docs.lang-banner'

const { frontmatter, localeIndex, page } = useData()
const route = useRoute()
const target = ref<'fr' | 'es' | 'nl' | 'de' | 'zh' | null>(null)
const hash = ref('')

const langTag = computed(() => (target.value === 'zh' ? 'zh-Hans' : target.value ?? undefined))
const strings = computed(() => (target.value ? STRINGS[target.value].banner : null))
const href = computed(() => {
  const path = page.value.relativePath.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')
  return withBase(`/${target.value}/${path}`) + hash.value
})

function stored(): string | null {
  try {
    return localStorage.getItem(STORAGE_KEY)
  } catch {
    return null
  }
}

function store(value: string): void {
  try {
    localStorage.setItem(STORAGE_KEY, value)
  } catch {
    return
  }
}

function syncHash(): void {
  hash.value = location.hash
}

function evaluate(): void {
  target.value = null
  syncHash()
  if (localeIndex.value !== 'root' || stored() !== null) return
  const tag = (navigator.languages?.[0] ?? navigator.language ?? '').toLowerCase()
  const [primary, second] = tag.split(/[-_]/)
  const lang =
    primary === 'zh'
      ? second === undefined || ['hans', 'cn', 'sg', 'my'].includes(second)
        ? 'zh'
        : null
      : primary
  const alternates: string[] = frontmatter.value.alternates ?? []
  if (
    (lang === 'fr' || lang === 'es' || lang === 'nl' || lang === 'de' || lang === 'zh') &&
    alternates.includes(lang)
  ) {
    target.value = lang
  }
}

function choose(): void {
  if (target.value) store(target.value)
}

function dismiss(): void {
  store('en')
  target.value = null
}

onMounted(() => {
  window.addEventListener('hashchange', syncHash)
  evaluate()
})
onUnmounted(() => window.removeEventListener('hashchange', syncHash))
watch(() => route.path, evaluate)
</script>

<template>
  <aside
    v-if="target && strings"
    class="y-lang-banner"
    :lang="langTag"
    role="region"
    :aria-label="strings.regionLabel"
  >
    <p class="y-lang-banner__text">{{ strings.text }}</p>
    <div class="y-lang-banner__actions">
      <a class="y-lang-banner__action" :href="href" :hreflang="langTag" @click="choose">{{
        strings.action
      }}</a>
      <button type="button" class="y-lang-banner__dismiss" @click="dismiss">
        {{ strings.dismiss }}
      </button>
    </div>
  </aside>
</template>
