<script setup lang="ts">
defineProps<{
	title: string
	subtitle?: string
	image?: string | null
	/** Show the image sharp in the corner (instance icons) as well as blurred behind. */
	showIcon?: boolean
	/** Show the image as-is (banners) instead of a blurred glow. */
	sharp?: boolean
	/** Small square icon shown in the corner (when `image` is a banner). */
	icon?: string | null
	selected?: boolean
}>()
</script>

<template>
	<button class="tile" :class="{ on: selected }" :aria-pressed="selected">
		<span class="art" :class="{ empty: !image, sharp }">
			<img v-if="image" :src="image" alt="" />
		</span>
		<img v-if="image && showIcon" :src="image" alt="" class="icon" />
		<img v-else-if="icon" :src="icon" alt="" class="icon" />
		<span class="lab">
			<span class="name">{{ title }}</span>
			<small v-if="subtitle">{{ subtitle }}</small>
		</span>
		<span class="ring" aria-hidden="true" />
	</button>
</template>

<style scoped>
.tile {
	--notch: polygon(
		14px 0,
		calc(100% - 14px) 0,
		100% 14px,
		100% calc(100% - 14px),
		calc(100% - 14px) 100%,
		14px 100%,
		0 calc(100% - 14px),
		0 14px
	);
	position: relative;
	flex: none;
	width: 13rem;
	height: 7.6rem;
	padding: 0;
	border: none;
	background: #121412;
	clip-path: var(--notch);
	cursor: pointer;
	text-align: left;
	transition: filter 0.3s cubic-bezier(0.22, 1, 0.36, 1);
}

.tile:hover {
	filter: brightness(1.15);
}

.tile.on {
	filter: drop-shadow(0 0 14px rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.35));
}

.art {
	position: absolute;
	inset: 0;
	overflow: hidden;
}

.art img {
	width: 100%;
	height: 100%;
	object-fit: cover;
	filter: blur(18px) saturate(1.5) brightness(0.85);
	transform: scale(1.3);
}

.art.sharp img {
	/* banners are busy screenshots: soften them so the label stays readable */
	filter: blur(1.5px) brightness(0.5) saturate(1.15);
	transform: scale(1.05);
}

.art.empty {
	background:
		radial-gradient(
			70% 90% at 80% 20%,
			rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.18),
			transparent 70%
		),
		linear-gradient(150deg, #1a1d1a, #0b0c0b);
}

.icon {
	position: absolute;
	top: 0.7rem;
	left: 0.75rem;
	width: 2.6rem;
	height: 2.6rem;
	border-radius: 0.6rem;
	object-fit: cover;
	image-rendering: pixelated;
	box-shadow: 0 6px 16px rgba(0, 0, 0, 0.45);
}

.lab {
	position: absolute;
	left: 0;
	right: 0;
	bottom: 0;
	padding: 2rem 0.8rem 0.6rem;
	background: linear-gradient(0deg, rgba(0, 0, 0, 0.92) 30%, transparent);
	display: flex;
	flex-direction: column;
}

.name {
	font-size: 0.85rem;
	font-weight: 700;
	color: var(--color-contrast);
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}

small {
	font-size: 0.72rem;
	color: var(--color-secondary);
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
}

.ring {
	position: absolute;
	inset: 0;
	clip-path: var(--notch);
	box-shadow: inset 0 0 0 2px transparent;
	transition: box-shadow 0.3s cubic-bezier(0.22, 1, 0.36, 1);
	pointer-events: none;
}

.tile.on .ring {
	box-shadow: inset 0 0 0 2px var(--color-brand);
}

.tile:focus-visible .ring {
	box-shadow: inset 0 0 0 2px #fff;
}

.tile:focus-visible {
	outline: none;
}

@media (prefers-reduced-motion: reduce) {
	.tile,
	.ring {
		transition: none;
	}
}
</style>
