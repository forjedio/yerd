import { basename, dirname } from 'node:path'
import { defineLoader } from 'vitepress'

/** File names of the localised screenshot variants under public/images/<locale>/. */
export interface ImageVariants {
  fr: string[]
  es: string[]
  nl: string[]
  de: string[]
  zh: string[]
}

declare const data: ImageVariants
export { data }

// Build-time manifest of the localised screenshots that exist, so the theme
// only ever points at a variant that is really there (a missing directory
// simply yields an empty list and every image falls back to English).
export default defineLoader({
  watch: [
    '../../public/images/fr/*.png',
    '../../public/images/fr/*.webp',
    '../../public/images/es/*.png',
    '../../public/images/es/*.webp',
    '../../public/images/nl/*.png',
    '../../public/images/nl/*.webp',
    '../../public/images/de/*.png',
    '../../public/images/de/*.webp',
    '../../public/images/zh/*.png',
    '../../public/images/zh/*.webp',
  ],
  load(files: string[]): ImageVariants {
    const names = (locale: string): string[] =>
      files
        .filter((f) => basename(dirname(f)) === locale)
        .map((f) => basename(f))
        .sort()
    return { fr: names('fr'), es: names('es'), nl: names('nl'), de: names('de'), zh: names('zh') }
  },
})
