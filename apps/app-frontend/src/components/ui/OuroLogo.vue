<script setup lang="ts">
import OuroMark from '@/components/ui/OuroMark.vue'

withDefaults(defineProps<{ showText?: boolean }>(), { showText: true })
</script>

<template>
	<span class="ouro-logo">
		<OuroMark class="ouro-logo__mark" />
		<span v-if="showText" class="ouro-logo__text">Ouro</span>
	</span>
</template>

<style scoped>
.ouro-logo {
	display: inline-flex;
	align-items: center;
	gap: 0.4em;
	height: 1em;
	line-height: 1;
}

.ouro-logo__mark {
	height: 100%;
	width: 1em;
}

.ouro-logo__text {
	font-weight: 800;
	letter-spacing: -0.02em;
	background: var(--ouro-gradient, linear-gradient(90deg, #4dff00, #d8ffa8));
	-webkit-background-clip: text;
	background-clip: text;
	color: transparent;
}
</style>
