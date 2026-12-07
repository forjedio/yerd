<script setup lang="ts">
import DefaultTheme from 'vitepress/theme'
import LanguageBanner from './components/LanguageBanner.vue'
import Lightbox from './components/Lightbox.vue'

// Wrap the default theme layout so the single global <Lightbox> overlay and
// the fixed-position <LanguageBanner> are mounted once for every page (via the
// `layout-bottom` slot). The home page supplies its own layout component, so
// no hero slots are overridden here.
const { Layout } = DefaultTheme
</script>

<template>
  <Layout>
    <template #layout-bottom>
      <Lightbox />
      <LanguageBanner />
    </template>
  </Layout>
</template>
