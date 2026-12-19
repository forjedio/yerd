import { computed, type ComputedRef } from 'vue'
import { useData } from 'vitepress'
import { data as variants } from './images.data'

/** The site's locale keys, as VitePress reports them in `localeIndex`. */
export type LocaleKey = 'root' | 'fr' | 'es' | 'nl' | 'de' | 'zh'

/** Text the theme's own components render, outside any page's frontmatter. */
export interface ThemeStrings {
  enlarge: (alt: string) => string
  enlargeScreenshot: string
  close: string
  playVideo: (title: string) => string
  markYes: string
  markNo: string
  markPartly: string
  feature: string
  shortVersion: string
  sourcesNote: string
  tellUs: string
  allAlternatives: string
  allAlternativesBlurb: string
  banner: { text: string; action: string; dismiss: string; regionLabel: string }
  release: ReleaseStrings
}

/** Chrome of the release-notes pages, around the frontmatter content. */
export interface ReleaseStrings {
  sectionsLabel: string
  contributors: string
  fixes: string
  upgrade: string
  fixTag: string
  readGuide: string
  creditWith: string
  firstContribution: string
  avatarAlt: (name: string) => string
  compareLabel: (before: string, after: string) => string
}

/**
 * Theme strings per locale. French uses "vous", Spanish "tú", Dutch "je", German
 * "du", Simplified Chinese follows the app's catalog style.
 */
export const STRINGS: Record<LocaleKey, ThemeStrings> = {
  root: {
    enlarge: (alt) => `Enlarge: ${alt}`,
    enlargeScreenshot: 'Enlarge screenshot',
    close: 'Close',
    playVideo: (title) => `Play video: ${title}`,
    markYes: 'Yes',
    markNo: 'No',
    markPartly: 'Partly',
    feature: 'Feature',
    shortVersion: 'The short version',
    sourcesNote:
      'Prices and features change; the linked pages are the authority. Spotted something out of date?',
    tellUs: 'Tell us',
    allAlternatives: 'All alternatives, side by side',
    allAlternativesBlurb: 'Yerd, Herd, Lerd, Flock and EnvKit in one table.',
    banner: {
      text: 'This page is available in English.',
      action: 'Read in English',
      dismiss: 'No thanks',
      regionLabel: 'Language suggestion',
    },
    release: {
      sectionsLabel: 'Release sections',
      contributors: 'Contributors',
      fixes: 'Fixes',
      upgrade: 'Upgrade',
      fixTag: 'FIX',
      readGuide: 'Read the guide →',
      creditWith: 'with',
      firstContribution: 'FIRST CONTRIBUTION',
      avatarAlt: (name) => `${name}'s GitHub avatar`,
      compareLabel: (before, after) => `Drag to compare ${before} with ${after}`,
    },
  },
  fr: {
    enlarge: (alt) => `Agrandir : ${alt}`,
    enlargeScreenshot: "Agrandir la capture d'écran",
    close: 'Fermer',
    playVideo: (title) => `Lire la vidéo : ${title}`,
    markYes: 'Oui',
    markNo: 'Non',
    markPartly: 'En partie',
    feature: 'Fonctionnalité',
    shortVersion: 'En bref',
    sourcesNote:
      'Les prix et les fonctionnalités évoluent ; les pages liées font foi. Vous avez repéré une information obsolète ?',
    tellUs: 'Dites-le-nous',
    allAlternatives: 'Toutes les alternatives, côte à côte',
    allAlternativesBlurb: 'Yerd, Herd, Lerd, Flock et EnvKit dans un seul tableau.',
    banner: {
      text: 'Cette page est disponible en français.',
      action: 'Lire en français',
      dismiss: 'Non merci',
      regionLabel: 'Suggestion de langue',
    },
    release: {
      sectionsLabel: 'Sections de la version',
      contributors: 'Contributeurs',
      fixes: 'Correctifs',
      upgrade: 'Mise à niveau',
      fixTag: 'CORRECTIF',
      readGuide: 'Lire le guide →',
      creditWith: 'avec',
      firstContribution: 'PREMIÈRE CONTRIBUTION',
      avatarAlt: (name) => `Avatar GitHub de ${name}`,
      compareLabel: (before, after) => `Faites glisser pour comparer ${before} et ${after}`,
    },
  },
  es: {
    enlarge: (alt) => `Ampliar: ${alt}`,
    enlargeScreenshot: 'Ampliar captura de pantalla',
    close: 'Cerrar',
    playVideo: (title) => `Reproducir video: ${title}`,
    markYes: 'Sí',
    markNo: 'No',
    markPartly: 'En parte',
    feature: 'Función',
    shortVersion: 'En resumen',
    sourcesNote:
      'Los precios y las funciones cambian; las páginas enlazadas son la referencia. ¿Has visto algo desactualizado?',
    tellUs: 'Avísanos',
    allAlternatives: 'Todas las alternativas, lado a lado',
    allAlternativesBlurb: 'Yerd, Herd, Lerd, Flock y EnvKit en una sola tabla.',
    banner: {
      text: 'Esta página está disponible en español.',
      action: 'Leer en español',
      dismiss: 'No, gracias',
      regionLabel: 'Sugerencia de idioma',
    },
    release: {
      sectionsLabel: 'Secciones de la versión',
      contributors: 'Colaboradores',
      fixes: 'Correcciones',
      upgrade: 'Actualizar',
      fixTag: 'CORRECCIÓN',
      readGuide: 'Leer la guía →',
      creditWith: 'con',
      firstContribution: 'PRIMERA CONTRIBUCIÓN',
      avatarAlt: (name) => `Avatar de GitHub de ${name}`,
      compareLabel: (before, after) => `Arrastra para comparar ${before} con ${after}`,
    },
  },
  nl: {
    enlarge: (alt) => `Vergroten: ${alt}`,
    enlargeScreenshot: 'Screenshot vergroten',
    close: 'Sluiten',
    playVideo: (title) => `Video afspelen: ${title}`,
    markYes: 'Ja',
    markNo: 'Nee',
    markPartly: 'Deels',
    feature: 'Functie',
    shortVersion: 'In het kort',
    sourcesNote:
      "Prijzen en functies veranderen; de gelinkte pagina's zijn leidend. Zie je iets wat verouderd is?",
    tellUs: 'Laat het ons weten',
    allAlternatives: 'Alle alternatieven naast elkaar',
    allAlternativesBlurb: 'Yerd, Herd, Lerd, Flock en EnvKit in één tabel.',
    banner: {
      text: 'Deze pagina is beschikbaar in het Nederlands.',
      action: 'Lees in het Nederlands',
      dismiss: 'Nee, bedankt',
      regionLabel: 'Taalsuggestie',
    },
    release: {
      sectionsLabel: 'Onderdelen van de release',
      contributors: 'Bijdragers',
      fixes: 'Oplossingen',
      upgrade: 'Upgraden',
      fixTag: 'FIX',
      readGuide: 'Lees de gids →',
      creditWith: 'met',
      firstContribution: 'EERSTE BIJDRAGE',
      avatarAlt: (name) => `GitHub-avatar van ${name}`,
      compareLabel: (before, after) => `Sleep om ${before} met ${after} te vergelijken`,
    },
  },
  de: {
    enlarge: (alt) => `Vergrößern: ${alt}`,
    enlargeScreenshot: 'Screenshot vergrößern',
    close: 'Schließen',
    playVideo: (title) => `Video abspielen: ${title}`,
    markYes: 'Ja',
    markNo: 'Nein',
    markPartly: 'Teilweise',
    feature: 'Funktion',
    shortVersion: 'Kurz gesagt',
    sourcesNote:
      'Preise und Funktionen ändern sich; maßgeblich sind die verlinkten Seiten. Ist dir etwas Veraltetes aufgefallen?',
    tellUs: 'Sag uns Bescheid',
    allAlternatives: 'Alle Alternativen im direkten Vergleich',
    allAlternativesBlurb: 'Yerd, Herd, Lerd, Flock und EnvKit in einer Tabelle.',
    banner: {
      text: 'Diese Seite gibt es auch auf Deutsch.',
      action: 'Auf Deutsch lesen',
      dismiss: 'Nein danke',
      regionLabel: 'Sprachvorschlag',
    },
    release: {
      sectionsLabel: 'Abschnitte der Version',
      contributors: 'Mitwirkende',
      fixes: 'Fehlerbehebungen',
      upgrade: 'Aktualisieren',
      fixTag: 'FIX',
      readGuide: 'Zur Anleitung →',
      creditWith: 'mit',
      firstContribution: 'ERSTER BEITRAG',
      avatarAlt: (name) => `GitHub-Avatar von ${name}`,
      compareLabel: (before, after) => `Ziehen, um ${before} mit ${after} zu vergleichen`,
    },
  },
  zh: {
    enlarge: (alt) => `放大：${alt}`,
    enlargeScreenshot: '放大截图',
    close: '关闭',
    playVideo: (title) => `播放视频：${title}`,
    markYes: '是',
    markNo: '否',
    markPartly: '部分',
    feature: '功能',
    shortVersion: '简而言之',
    sourcesNote: '价格和功能会有变化，请以链接页面为准。发现内容过时了？',
    tellUs: '告诉我们',
    allAlternatives: '所有替代方案一览',
    allAlternativesBlurb: 'Yerd、Herd、Lerd、Flock 和 EnvKit 汇总在一张表中。',
    banner: {
      text: '本页面提供简体中文版本。',
      action: '阅读简体中文版',
      dismiss: '不用了，谢谢',
      regionLabel: '语言建议',
    },
    release: {
      sectionsLabel: '版本内容',
      contributors: '贡献者',
      fixes: '问题修复',
      upgrade: '升级',
      fixTag: 'FIX',
      readGuide: '阅读指南 →',
      creditWith: '与',
      firstContribution: '首次贡献',
      avatarAlt: (name) => `${name} 的 GitHub 头像`,
      compareLabel: (before, after) => `拖动以对比${before}与${after}`,
    },
  },
}

/** Narrows VitePress's `localeIndex` to a known locale, defaulting to English. */
export function toLocaleKey(localeIndex: string): LocaleKey {
  return localeIndex === 'fr' ||
    localeIndex === 'es' ||
    localeIndex === 'nl' ||
    localeIndex === 'de' ||
    localeIndex === 'zh'
    ? localeIndex
    : 'root'
}

/** The theme strings for the current page's locale. */
export function useThemeStrings(): ComputedRef<ThemeStrings> {
  const { localeIndex } = useData()
  return computed(() => STRINGS[toLocaleKey(localeIndex.value)])
}

/** Prefixes an absolute site path with the locale (`/vs/` becomes `/fr/vs/`). */
export function localePath(path: string, localeIndex: string): string {
  const key = toLocaleKey(localeIndex)
  return key === 'root' ? path : `/${key}${path}`
}

/**
 * The localised variant of a screenshot (`/images/fr/<name>`) when the build
 * found one, otherwise the English `src`, so a missing variant never 404s.
 */
export function localizedImage(src: string, localeIndex: string): string {
  const key = toLocaleKey(localeIndex)
  if (key === 'root' || !src.startsWith('/images/')) return src
  const name = src.slice('/images/'.length)
  return !name.includes('/') && variants[key].includes(name) ? `/images/${key}/${name}` : src
}
