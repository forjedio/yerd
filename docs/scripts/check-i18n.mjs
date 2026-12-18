/**
 * Checks the French, Spanish, Dutch, German and Simplified Chinese docs against
 * the English source.
 * Run it after `npm run build`, from `docs/`:
 *
 *   npm run check:i18n            fail (exit 1) on any problem
 *   npm run check:i18n -- --warn  print problems as warnings, always exit 0
 *
 * Source checks, on the Markdown under fr/, es/, nl/, de/ and zh/:
 *   S1  the same pages exist as the in-scope English set (index, guide,
 *       reference, vs, releases), with no extras on either side
 *   S2  fenced code blocks (mermaid aside) match English byte for byte, in order,
 *       including the info string
 *   S3  every /images/... path in a `light`/`dark` attribute or frontmatter key
 *       exists under public/
 *   S4  no absolute in-scope link (/guide, /reference, /vs, /releases) lacks the
 *       locale prefix
 *
 * Built check, on .vitepress/dist (missing dist always fails, even with --warn):
 *   B1  heading ids of each fr/es/nl/de/zh page equal the English ones, in order
 *
 * It also prints how many localised pages still carry the seed marker; that
 * notice never fails the run.
 */
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { dirname, join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..')
const DIST = join(ROOT, '.vitepress', 'dist')
const PUBLIC = join(ROOT, 'public')
const LOCALES = ['fr', 'es', 'nl', 'de', 'zh']
const SECTIONS = ['guide', 'reference', 'vs', 'releases']
const SEED_MARKER = '<!-- i18n:seed -->'
const FENCE_OPEN = /^\s*(`{3,}|~{3,})(.*)$/
const IMAGE_REF = /\b(?:light|dark)\s*[=:]\s*["']?(\/images\/[^"'\s>?#]+)/g
const UNPREFIXED_MD_LINK = /\]\(\/(guide|reference|vs|releases)(?=[/)#?]|$)/g
const UNPREFIXED_FM_LINK = /^\s*-?\s*(?:link|href):\s*["']?\/(guide|reference|vs|releases)(?=[/"'\s#?]|$)/
const HEADING = /<h([1-6])\b[^>]*\bid="([^"]*)"[^>]*>([\s\S]*?)<\/h\1>/g

/** Lists every `.md` file under `dir`, as paths relative to `base`. */
function walk(dir, base) {
  if (!existsSync(dir)) return []
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const full = join(dir, entry.name)
    if (entry.isDirectory()) return walk(full, base)
    return entry.name.endsWith('.md') ? [relative(base, full)] : []
  })
}

/** The in-scope English pages, as paths relative to docs/. */
function englishPages() {
  const pages = SECTIONS.flatMap((s) => walk(join(ROOT, s), ROOT))
  return new Set(['index.md', ...pages].map(toPosix))
}

/** The pages of one locale, as paths relative to that locale's directory. */
function localePages(locale) {
  return new Set(walk(join(ROOT, locale), join(ROOT, locale)).map(toPosix))
}

function toPosix(path) {
  return path.split('\\').join('/')
}

function read(path) {
  return readFileSync(join(ROOT, path), 'utf8')
}

/** Fenced code blocks of a Markdown file in order, mermaid excluded. */
function codeBlocks(source) {
  const blocks = []
  let open = null
  for (const line of source.split('\n')) {
    if (open) {
      open.lines.push(line)
      const close = line.trim()
      if (close.length >= open.fence.length && close === open.fence[0].repeat(close.length)) {
        if (!open.mermaid) blocks.push(open.lines.join('\n'))
        open = null
      }
      continue
    }
    const match = FENCE_OPEN.exec(line)
    if (match) {
      open = { fence: match[1], mermaid: /^mermaid\b/.test(match[2].trim()), lines: [line] }
    }
  }
  return blocks
}

/** Built HTML path of a page, relative to dist. */
function htmlPath(page) {
  return page.replace(/\.md$/, '.html')
}

/** Heading ids and their plain text, in document order. */
function headings(html) {
  return [...html.matchAll(HEADING)].map((m) => ({
    id: m[2],
    text: m[3].replaceAll(/<[^>]*>/g, '').replaceAll(/&ZeroWidthSpace;|\u200b/g, '').trim(),
  }))
}

function checkParity(locale, english, localised, problems) {
  for (const page of english) {
    if (!localised.has(page)) problems.push(`${locale}/${page}: S1 missing (English page has no ${locale} counterpart)`)
  }
  for (const page of localised) {
    if (!english.has(page)) problems.push(`${locale}/${page}: S1 extra (no English page ${page})`)
  }
}

function checkCode(file, englishSource, source, problems) {
  const expected = codeBlocks(englishSource)
  const actual = codeBlocks(source)
  if (expected.length !== actual.length) {
    problems.push(`${file}: S2 has ${actual.length} code blocks, English has ${expected.length}`)
  }
  const shared = Math.min(expected.length, actual.length)
  for (let i = 0; i < shared; i += 1) {
    if (expected[i] !== actual[i]) {
      problems.push(`${file}: S2 code block ${i + 1} differs from English (starts: ${actual[i].split('\n')[0]})`)
    }
  }
}

function checkImages(file, source, problems) {
  for (const match of source.matchAll(IMAGE_REF)) {
    if (!existsSync(join(PUBLIC, match[1]))) problems.push(`${file}: S3 image ${match[1]} not found under public/`)
  }
}

function checkLinks(file, source, problems) {
  source.split('\n').forEach((line, i) => {
    const unprefixed = [...line.matchAll(UNPREFIXED_MD_LINK)].map((m) => m[1])
    const fm = UNPREFIXED_FM_LINK.exec(line)
    if (fm) unprefixed.push(fm[1])
    for (const section of unprefixed) {
      problems.push(`${file}:${i + 1}: S4 link to /${section} has no locale prefix`)
    }
  })
}

function checkAnchors(locale, page, problems) {
  const file = `${locale}/${page}`
  const englishHtml = join(DIST, htmlPath(page))
  const localisedHtml = join(DIST, locale, htmlPath(page))
  if (!existsSync(englishHtml) || !existsSync(localisedHtml)) {
    problems.push(`${file}: B1 built page missing in .vitepress/dist (rebuild)`)
    return
  }
  const expected = headings(readFileSync(englishHtml, 'utf8'))
  const actual = headings(readFileSync(localisedHtml, 'utf8'))
  if (expected.length !== actual.length) {
    problems.push(`${file}: B1 has ${actual.length} headings with ids, English has ${expected.length}`)
  }
  const shared = Math.min(expected.length, actual.length)
  for (let i = 0; i < shared; i += 1) {
    if (expected[i].id !== actual[i].id) {
      problems.push(
        `${file}: B1 heading ${i + 1} "${actual[i].text}" has id "${actual[i].id}", expected {#${expected[i].id}}`,
      )
    }
  }
}

function main() {
  const warnOnly = process.argv.includes('--warn')
  if (!existsSync(DIST)) {
    console.error('check-i18n: .vitepress/dist not found, run npm run build first')
    process.exit(1)
  }
  const english = englishPages()
  const problems = []
  let seeded = 0
  for (const locale of LOCALES) {
    const localised = localePages(locale)
    checkParity(locale, english, localised, problems)
    for (const page of localised) {
      const file = `${locale}/${page}`
      const source = read(file)
      if (source.includes(SEED_MARKER)) seeded += 1
      checkImages(file, source, problems)
      checkLinks(file, source, problems)
      if (!english.has(page)) continue
      checkCode(file, read(page), source, problems)
      checkAnchors(locale, page, problems)
    }
  }
  const prefix = warnOnly ? 'warning: ' : ''
  for (const problem of problems) console.error(`${prefix}${problem}`)
  console.log(`check-i18n: ${problems.length} problem(s)`)
  console.log(`${seeded} pages still seeded`)
  process.exit(problems.length > 0 && !warnOnly ? 1 : 0)
}

main()
