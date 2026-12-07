<script setup lang="ts">
import { computed } from 'vue'
import { useData, withBase } from 'vitepress'
import ClosingSection from '../home/ClosingSection.vue'
import type { HeroAction } from '../home/HeroSection.vue'
import { localePath, toLocaleKey, useThemeStrings } from '../../i18n'
import SectionHead from '../home/SectionHead.vue'
import CompareTable from './CompareTable.vue'
import type { Column, RowGroup } from './cells'
import { comparisons } from './comparisons'

// A "Yerd vs X" page, or the hub at /vs/, selected by `layout: CompareLayout`.
// Every string comes from the page's frontmatter; each section is optional, so
// the hub simply leaves out the verdict and the "where X fits better" block.

interface Head {
  eyebrow: string
  heading: string
  sub?: string
}

interface Frontmatter {
  slug?: string
  hero: {
    pill: string
    lines: string[]
    accent: string
    tagline: string
    actions: HeroAction[]
  }
  verdict?: {
    yerd: { title: string; points: string[] }
    them: { title: string; points: string[] }
  }
  table: Head & {
    caption: string
    columns: Column[]
    groups: RowGroup[]
    checked: string
    sources: { text: string; link: string }[]
  }
  gains?: Head & { items: { title: string; text: string; link?: string }[] }
  fits?: Head & { items: { title: string; text: string }[] }
  switching?: Head & { text: string; link: { text: string; href: string } }
  faq?: { head: Head; items: { q: string; a: string }[] }
  others: Head
  closing: { lines: string[]; sub: string; actions: HeroAction[] }
}

const { frontmatter, localeIndex } = useData()
const s = useThemeStrings()
const fm = computed(() => frontmatter.value as Frontmatter)

const others = computed(() => comparisons.filter((c) => c.slug !== fm.value.slug))
</script>

<template>
  <div class="y-home y-cmp">
    <section class="y-cmp-hero y-glow y-glow--hero">
      <div class="y-cmp-hero__inner">
        <p class="y-pill"><span class="y-pill__dot" />{{ fm.hero.pill }}</p>
        <h1 class="y-hero__title">
          <span v-for="line in fm.hero.lines" :key="line">{{ line }}</span>
          <span class="y-hero__accent">{{ fm.hero.accent }}</span>
        </h1>
        <p class="y-hero__tagline">{{ fm.hero.tagline }}</p>
        <div class="y-hero__actions">
          <a
            v-for="action in fm.hero.actions"
            :key="action.link"
            class="y-btn"
            :class="action.theme === 'alt' ? 'y-btn--alt' : 'y-btn--brand'"
            :href="action.link"
            >{{ action.text }}</a
          >
        </div>
      </div>
    </section>

    <section v-if="fm.verdict" class="y-section y-cmp-verdict" :aria-label="s.shortVersion">
      <div class="y-cmp-verdict__card is-primary">
        <h2 class="y-cmp-verdict__title">{{ fm.verdict.yerd.title }}</h2>
        <ul>
          <li v-for="point in fm.verdict.yerd.points" :key="point">{{ point }}</li>
        </ul>
      </div>
      <div class="y-cmp-verdict__card">
        <h2 class="y-cmp-verdict__title">{{ fm.verdict.them.title }}</h2>
        <ul>
          <li v-for="point in fm.verdict.them.points" :key="point">{{ point }}</li>
        </ul>
      </div>
    </section>

    <section id="features" class="y-section">
      <SectionHead :eyebrow="fm.table.eyebrow" :heading="fm.table.heading" :sub="fm.table.sub" />
      <CompareTable :columns="fm.table.columns" :groups="fm.table.groups" :caption="fm.table.caption" />
      <p class="y-cmp-sources">
        {{ fm.table.checked }}
        <template v-for="(source, i) in fm.table.sources" :key="source.link">
          <a :href="source.link" target="_blank" rel="noopener">{{ source.text }}</a
          >{{ i < fm.table.sources.length - 1 ? ', ' : '.' }}
        </template>
        {{ s.sourcesNote }}
        <a href="https://github.com/forjedio/yerd/issues" target="_blank" rel="noopener">{{ s.tellUs }}</a>.
      </p>
    </section>

    <section v-if="fm.gains" class="y-section y-glow y-glow--left">
      <SectionHead :eyebrow="fm.gains.eyebrow" :heading="fm.gains.heading" :sub="fm.gains.sub" />
      <ul class="y-cards">
        <li v-for="item in fm.gains.items" :key="item.title" class="y-card">
          <component :is="item.link ? 'a' : 'div'" :href="item.link" class="y-card__body y-cmp-card">
            <h3 class="y-card__title">{{ item.title }}</h3>
            <p class="y-card__text">{{ item.text }}</p>
          </component>
        </li>
      </ul>
    </section>

    <section v-if="fm.fits" class="y-section">
      <SectionHead :eyebrow="fm.fits.eyebrow" :heading="fm.fits.heading" :sub="fm.fits.sub" />
      <ul class="y-cmp-fits">
        <li v-for="item in fm.fits.items" :key="item.title" class="y-cmp-fits__item">
          <h3 class="y-cmp-fits__title">{{ item.title }}</h3>
          <p class="y-cmp-fits__text">{{ item.text }}</p>
        </li>
      </ul>
    </section>

    <section v-if="fm.switching" class="y-section">
      <div class="y-cmp-switch">
        <SectionHead :eyebrow="fm.switching.eyebrow" :heading="fm.switching.heading" />
        <p class="y-cmp-switch__text">{{ fm.switching.text }}</p>
        <a class="y-btn y-btn--alt" :href="withBase(fm.switching.link.href)">{{ fm.switching.link.text }}</a>
      </div>
    </section>

    <section v-if="fm.faq" class="y-section">
      <SectionHead v-bind="fm.faq.head" />
      <div class="y-cmp-faq">
        <details v-for="item in fm.faq.items" :key="item.q" class="y-cmp-faq__item">
          <summary class="y-cmp-faq__q">{{ item.q }}</summary>
          <p class="y-cmp-faq__a">{{ item.a }}</p>
        </details>
      </div>
    </section>

    <section class="y-section">
      <SectionHead v-bind="fm.others" />
      <ul class="y-cmp-others">
        <li v-for="c in others" :key="c.slug">
          <a class="y-cmp-others__link" :href="withBase(localePath(`/vs/${c.slug}`, localeIndex))">
            <span class="y-cmp-others__name">Yerd vs {{ c.name }}</span>
            <span class="y-cmp-others__blurb">{{ c.blurb[toLocaleKey(localeIndex)] }}</span>
            <span class="y-cmp-others__arrow" aria-hidden="true">→</span>
          </a>
        </li>
        <li v-if="fm.slug">
          <a class="y-cmp-others__link" :href="withBase(localePath('/vs/', localeIndex))">
            <span class="y-cmp-others__name">{{ s.allAlternatives }}</span>
            <span class="y-cmp-others__blurb">{{ s.allAlternativesBlurb }}</span>
            <span class="y-cmp-others__arrow" aria-hidden="true">→</span>
          </a>
        </li>
      </ul>
    </section>

    <ClosingSection v-bind="fm.closing" />
  </div>
</template>
