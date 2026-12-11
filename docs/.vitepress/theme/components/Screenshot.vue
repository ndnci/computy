<script setup lang="ts">
import { withBase } from 'vitepress'

// A screenshot taken in both themes: both are rendered and CSS shows the one matching the
// site's theme, so there is no flash when the page loads. Each opens full size on click.
// Generated screens come from the `screenshots` branch (fetched into public/screenshots by
// docs.yml and scripts/screenshots/fetch.sh); static ones live in public/images.
const props = withDefaults(defineProps<{ name: string; alt: string; caption?: string; folder?: string }>(), {
  folder: 'screenshots',
})
const src = (theme: 'light' | 'dark') => withBase(`/${props.folder}/${props.name}-${theme}.png`)
</script>

<template>
  <figure class="sl-shot">
    <a class="sl-shot-light" :href="src('light')" target="_blank" rel="noopener">
      <img :src="src('light')" :alt="`${alt}, light theme`" loading="lazy" />
    </a>
    <a class="sl-shot-dark" :href="src('dark')" target="_blank" rel="noopener">
      <img :src="src('dark')" :alt="`${alt}, dark theme`" loading="lazy" />
    </a>
    <figcaption v-if="caption">{{ caption }}</figcaption>
  </figure>
</template>
