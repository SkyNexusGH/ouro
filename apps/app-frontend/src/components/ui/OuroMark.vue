<script setup lang="ts">
import { computed } from 'vue'

import logoSvg from '@/assets/branding/ouro-logo-themed.svg?raw'

// The Ouro logo drawn inline so its gradient follows the theme accent
// (--ouro-lime → --ouro-lime-pale). Each copy gets its own SVG ids, so several
// logos on one screen don't share clip paths/gradients.
const uid = `ouro-mark-${Math.random().toString(36).slice(2, 10)}`

const markup = computed(() =>
	logoSvg
		.replace(/id="([^"]+)"/g, (_m, id) => `id="${uid}-${id}"`)
		.replace(/url\(#([^)]+)\)/g, (_m, id) => `url(#${uid}-${id})`)
		.replace('<svg ', '<svg aria-hidden="true" focusable="false" '),
)
</script>

<template>
	<!-- eslint-disable-next-line vue/no-v-html -- trusted, bundled logo markup -->
	<span class="ouro-mark" v-html="markup" />
</template>

<style scoped>
.ouro-mark {
	display: inline-flex;
	line-height: 0;
}

.ouro-mark :deep(svg) {
	width: 100%;
	height: 100%;
}
</style>
