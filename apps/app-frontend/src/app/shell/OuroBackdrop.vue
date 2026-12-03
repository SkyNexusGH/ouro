<script setup lang="ts">
import { backdropImage } from '@/helpers/ouro-backdrop'
</script>

<template>
	<div class="ouro-backdrop" aria-hidden="true">
		<TransitionGroup name="backdrop-fade">
			<img v-if="backdropImage" :key="backdropImage" :src="backdropImage" alt="" />
		</TransitionGroup>
		<div class="fade" />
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
	filter: blur(70px) saturate(1.4);
	opacity: 0.32;
}

.fade {
	position: absolute;
	inset: 0;
	background: linear-gradient(180deg, rgba(0, 0, 0, 0.2) 0%, #000 70%);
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
