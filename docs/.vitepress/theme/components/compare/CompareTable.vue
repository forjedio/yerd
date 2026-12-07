<script setup lang="ts">
import { useThemeStrings } from '../../i18n'
import CompareMark from './CompareMark.vue'
import type { Column, RowGroup } from './cells'

// The feature matrix. The primary (Yerd) column is drawn as one raised card
// running the full height of the table, so group headings fill their cell in
// every column rather than spanning the row and cutting the card in pieces.
// The feature column sticks on narrow screens while the tools scroll under it.
defineProps<{ columns: Column[]; groups: RowGroup[]; caption: string }>()

const s = useThemeStrings()
</script>

<template>
  <div class="y-cmp-table" tabindex="0">
    <table :style="{ '--y-cmp-cols': columns.length }">
      <caption class="y-cmp-table__caption">{{ caption }}</caption>
      <thead>
        <tr>
          <th scope="col" class="y-cmp-table__feature"><span class="y-cmp-table__sr">{{ s.feature }}</span></th>
          <th
            v-for="col in columns"
            :key="col.name"
            scope="col"
            class="y-cmp-table__tool"
            :class="{ 'is-primary': col.primary }"
          >
            <span class="y-cmp-table__name">
              <svg v-if="col.primary" class="y-cmp-table__logo" viewBox="0 0 256 256" aria-hidden="true">
                <path d="M82 76 L128 140 L174 76 M128 140 L128 188" />
              </svg>
              {{ col.name }}
            </span>
          </th>
        </tr>
      </thead>
      <tbody v-for="group in groups" :key="group.name">
        <tr class="y-cmp-table__group">
          <th scope="rowgroup" class="y-cmp-table__feature">{{ group.name }}</th>
          <td
            v-for="col in columns"
            :key="col.name"
            class="y-cmp-table__cell"
            :class="{ 'is-primary': col.primary }"
            aria-hidden="true"
          />
        </tr>
        <tr v-for="row in group.rows" :key="row.feature" class="y-cmp-table__row">
          <th scope="row" class="y-cmp-table__feature">
            {{ row.feature }}
            <span v-if="row.hint" class="y-cmp-table__hint">{{ row.hint }}</span>
          </th>
          <td
            v-for="(col, i) in columns"
            :key="col.name"
            class="y-cmp-table__cell"
            :class="{ 'is-primary': col.primary }"
          >
            <CompareMark :value="row.cells[i] ?? 'no'" :primary="col.primary" />
          </td>
        </tr>
      </tbody>
      <tfoot aria-hidden="true">
        <tr>
          <td class="y-cmp-table__feature" />
          <td
            v-for="col in columns"
            :key="col.name"
            class="y-cmp-table__cell y-cmp-table__end"
            :class="{ 'is-primary': col.primary }"
          />
        </tr>
      </tfoot>
    </table>
  </div>
</template>
