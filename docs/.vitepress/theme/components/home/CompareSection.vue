<script setup lang="ts">
import { useData, withBase } from 'vitepress'
import { localePath, toLocaleKey } from '../../i18n'
import { comparisons } from '../compare/comparisons'
import SectionHead from './SectionHead.vue'

// The home page's links to the "Yerd vs X" pages.
defineProps<{ eyebrow: string; heading: string; sub: string; more: string }>()

const { localeIndex } = useData()
</script>

<template>
  <section class="y-section">
    <SectionHead :eyebrow="eyebrow" :heading="heading" :sub="sub" />
    <ul class="y-cmp-others y-cmp-others--four">
      <li v-for="c in comparisons" :key="c.slug">
        <a class="y-cmp-others__link" :href="withBase(localePath(`/vs/${c.slug}`, localeIndex))">
          <span class="y-cmp-others__name">Yerd vs {{ c.name }}</span>
          <span class="y-cmp-others__blurb">{{ c.blurb[toLocaleKey(localeIndex)] }}</span>
          <span class="y-cmp-others__arrow" aria-hidden="true">→</span>
        </a>
      </li>
    </ul>
    <p class="y-cmp-home__more">
      <a :href="withBase(localePath('/vs/', localeIndex))">{{ more }} →</a>
    </p>
  </section>
</template>
