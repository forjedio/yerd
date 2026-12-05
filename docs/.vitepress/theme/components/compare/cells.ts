/**
 * Comparison-table cell values as written in page frontmatter.
 *
 * A cell is `true`/`false`, one of the bare words `yes`, `no` or `partial`, the
 * same word followed by a colon and a short note (`partial: Pro only`), or any
 * other string, which is shown as plain text with no mark.
 */
export type Cell = boolean | string

export type Mark = 'yes' | 'no' | 'partial' | 'text'

export interface ParsedCell {
  mark: Mark
  note: string
}

const MARKS: readonly Mark[] = ['yes', 'no', 'partial']

/** Splits a frontmatter cell into its mark and optional note. */
export function parseCell(value: Cell): ParsedCell {
  if (typeof value === 'boolean') return { mark: value ? 'yes' : 'no', note: '' }
  const match = /^(yes|no|partial)(?::\s*(.*))?$/i.exec(value.trim())
  if (match) {
    const word = match[1].toLowerCase() as Mark
    if (MARKS.includes(word)) return { mark: word, note: match[2] ?? '' }
  }
  return { mark: 'text', note: value }
}

/** A column of a comparison table. */
export interface Column {
  name: string
  primary?: boolean
}

/** A row: the feature, then one cell per column in column order. */
export interface Row {
  feature: string
  hint?: string
  cells: Cell[]
}

/** A titled group of rows. */
export interface RowGroup {
  name: string
  rows: Row[]
}
