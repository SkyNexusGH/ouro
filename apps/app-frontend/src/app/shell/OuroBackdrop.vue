<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'

import { backdropImage } from '@/helpers/ouro-backdrop'
import { backgroundMode, customBackgroundUrl } from '@/helpers/ouro-theme'

const route = useRoute()

const image = computed(() => {
	if (backgroundMode.value === 'none') return null
	if (backgroundMode.value === 'image') return customBackgroundUrl.value
	// The blurred instance-art glow is shown on Home and instance pages (behind their hero).
	return route.path === '/' || route.path.startsWith('/instance/') ? backdropImage.value : null
})
const isCustom = computed(() => backgroundMode.value === 'image' && !!customBackgroundUrl.value)
</script>

<template>
	<div class="ouro-backdrop" aria-hidden="true">
		<TransitionGroup name="backdrop-fade">
			<img v-if="image" :key="image" :src="image" alt="" :class="{ custom: isCustom }" />
		</TransitionGroup>
		<div class="fade" :class="{ custom: isCustom }" />
	</div>
</template>

<style scoped>
.ouro-backdrop {
	position: absolute;
	inset: 0;
	z-index: 0;
	overflow: hidden;
	pointer-events: none;
	background: #000;
}

img {
	position: absolute;
	inset: -10%;
	width: 120%;
	height: 120%;
	object-fit: cover;
	filter: blur(48px) saturate(1.4) brightness(0.9);
	opacity: 0.75;
}

/* A custom background is shown sharper and stronger than the instance-art glow. */
img.custom {
	inset: 0;
	width: 100%;
	height: 100%;
	filter: blur(2px) brightness(0.55);
	opacity: 1;
}

.fade {
	position: absolute;
	inset: 0;
	background: linear-gradient(
		180deg,
		rgba(0, 0, 0, 0.15) 0%,
		rgba(0, 0, 0, 0.45) 30%,
		rgba(0, 0, 0, 0.9) 55%,
		#000 75%
	);
}

.fade.custom {
	background: linear-gradient(180deg, rgba(0, 0, 0, 0.15) 0%, rgba(0, 0, 0, 0.6) 100%);
}

.backdrop-fade-enter-active,
.backdrop-fade-leave-active {
	transition: opacity 0.8s ease;
}

.backdrop-fade-enter-from,
.backdrop-fade-leave-to {
	opacity: 0;
}
</style>
