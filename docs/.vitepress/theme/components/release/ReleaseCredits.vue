<script setup lang="ts">
import { useThemeStrings } from '../../i18n'
import { REPO } from './types'

// PR number chips plus "with @login" credits for community authors.
defineProps<{ prs?: number[]; credit?: string[] }>()

const s = useThemeStrings()
</script>

<template>
  <p v-if="prs?.length || credit?.length" class="y-credits">
    <a
      v-for="pr in prs"
      :key="pr"
      class="y-credits__pr"
      :href="`${REPO}/pull/${pr}`"
      target="_blank"
      rel="noopener"
      >#{{ pr }}</a
    >
    <span v-if="credit?.length" class="y-credits__by">
      {{ s.release.creditWith }}
      <a
        v-for="login in credit"
        :key="login"
        :href="`https://github.com/${login}`"
        target="_blank"
        rel="noopener"
        >@{{ login }}</a
      >
    </span>
  </p>
</template>
