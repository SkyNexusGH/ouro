<script setup lang="ts">
import { BoxIcon, PlayIcon, SpinnerIcon, SquareIcon } from '@modrinth/assets'
import dayjs from 'dayjs'
import relativeTime from 'dayjs/plugin/relativeTime'
import { computed, watch } from 'vue'

import { useInstanceActions } from '@/features/instances/use-instance-actions'
import { getInstanceIconUrl } from '@/helpers/instance'
import { setBackdropImage } from '@/helpers/ouro-backdrop'
import type { GameInstance } from '@/helpers/types'

dayjs.extend(relativeTime)

const props = defineProps<{ instance: GameInstance }>()

const actions = useInstanceActions(() => props.instance)

const iconUrl = computed(() => getInstanceIconUrl(props.instance.icon_path))
watch(iconUrl, (url) => setBackdropImage(url), { immediate: true })

const loaderLabel = computed(() => {
	const loader = props.instance.loader
	const name = loader === 'neoforge' ? 'NeoForge' : loader.charAt(0).toUpperCase() + loader.slice(1)
	return `${name} ${props.instance.game_version}`
})

const lastPlayedText = computed(() =>
	props.instance.last_played
		? `Last played ${dayjs(props.instance.last_played).fromNow()}`
		: 'Never played yet. Time for a first adventure!',
)

const playtimeText = computed(() => {
	const seconds =
		(props.instance.submitted_time_played ?? 0) + (props.instance.recent_time_played ?? 0)
	if (seconds < 60) return null
	const hours = seconds / 3600
	return hours >= 1 ? `${Math.round(hours)}h played` : `${Math.round(seconds / 60)}m played`
})

const buttonState = computed(() => {
	if (actions.playing.value) return 'playing'
	if (actions.installing.value || actions.modLoading.value) return 'loading'
	return 'ready'
})

async function onPlay(event: MouseEvent) {
	const el = event.currentTarget as HTMLElement
	el.classList.remove('launching')
	void el.offsetWidth
	el.classList.add('launching')
	if (actions.playing.value) await actions.stop(event)
	else await actions.play(event)
}
</script>

<template>
	<section class="hero" :aria-label="`Last played: ${instance.name}`">
		<div class="hero-art" :class="{ 'no-icon': !iconUrl }">
			<img v-if="iconUrl" :src="iconUrl" alt="" />
		</div>
		<img v-if="iconUrl" :src="iconUrl" alt="" class="hero-icon" />
		<div class="hero-stats">
			<span v-if="playtimeText" class="chip">{{ playtimeText }}</span>
		</div>
		<div class="hero-body">
			<div class="chip-row">
				<span class="chip lime">{{ instance.last_played ? 'Last played' : 'Ready to play' }}</span>
				<span class="chip">{{ loaderLabel }}</span>
			</div>
			<h1>{{ instance.name }}</h1>
			<p>{{ lastPlayedText }}</p>
			<div class="hero-actions">
				<button
					class="play"
					:class="buttonState"
					:disabled="buttonState === 'loading'"
					@click="onPlay"
				>
					<SpinnerIcon v-if="buttonState === 'loading'" class="animate-spin" aria-hidden="true" />
					<SquareIcon v-else-if="buttonState === 'playing'" aria-hidden="true" />
					<PlayIcon v-else aria-hidden="true" />
					{{ buttonState === 'playing' ? 'STOP' : buttonState === 'loading' ? 'LAUNCHING' : 'PLAY' }}
				</button>
				<button class="ghost" @click="actions.seeInstance()">
					<BoxIcon aria-hidden="true" />
					Open instance
				</button>
				<button class="ghost" @click="actions.addContent()">Add mods</button>
			</div>
		</div>
	</section>
</template>

<style scoped>
.hero {
	--spring: cubic-bezier(0.34, 1.56, 0.64, 1);
	--spring-strong: cubic-bezier(0.18, 1.9, 0.5, 1);
	position: relative;
	display: flex;
	align-items: flex-end;
	min-height: 300px;
	height: min(44vh, 400px);
	border-radius: 28px;
	overflow: hidden;
	isolation: isolate;
	border: 1px solid rgba(255, 255, 255, 0.06);
	animation: hero-pop 0.8s var(--spring) both;
}

@keyframes hero-pop {
	from {
		opacity: 0;
		transform: translateY(24px) scale(0.96);
	}
	to {
		opacity: 1;
		transform: none;
	}
}

.hero-art {
	position: absolute;
	inset: -30px;
	z-index: -2;
	transition: transform 6s ease;
}

.hero-art img {
	width: 100%;
	height: 100%;
	object-fit: cover;
	filter: blur(28px) saturate(1.5) brightness(0.85);
	transform: scale(1.2);
}

.hero-art.no-icon {
	background:
		radial-gradient(80% 80% at 80% 15%, rgba(255, 255, 255, 0.08), transparent 60%),
		radial-gradient(60% 60% at 90% 10%, rgba(77, 255, 0, 0.12), transparent 60%),
		linear-gradient(160deg, #0b0b0e, #121217 55%, #1a1a21);
}

.hero:hover .hero-art {
	transform: scale(1.06);
}

.hero::before {
	content: '';
	position: absolute;
	inset: 0;
	z-index: -1;
	background:
		linear-gradient(90deg, rgba(0, 0, 0, 0.85) 0%, rgba(0, 0, 0, 0.45) 45%, transparent 75%),
		linear-gradient(0deg, rgba(0, 0, 0, 0.7), transparent 55%);
}

.hero-icon {
	position: absolute;
	right: 3rem;
	top: 50%;
	width: min(28vh, 220px);
	height: min(28vh, 220px);
	object-fit: contain;
	filter: drop-shadow(0 18px 30px rgba(0, 0, 0, 0.6));
	transform: translateY(-50%) rotate(4deg);
	transition: transform 0.7s var(--spring-strong);
	image-rendering: pixelated;
}

.hero:hover .hero-icon {
	transform: translateY(-54%) rotate(-3deg) scale(1.05);
}

.hero-stats {
	position: absolute;
	top: 1.4rem;
	left: 2.5rem;
	display: flex;
	gap: 0.5rem;
}

.hero-body {
	max-width: 620px;
	padding: 2.25rem 2.5rem;
}

.chip-row {
	display: flex;
	flex-wrap: wrap;
	gap: 0.5rem;
	margin-bottom: 0.9rem;
}

.chip {
	padding: 0.25rem 0.75rem;
	border-radius: 999px;
	font-size: 0.8rem;
	font-weight: 600;
	color: var(--color-contrast);
	background: rgba(0, 0, 0, 0.45);
	border: 1px solid rgba(255, 255, 255, 0.12);
	backdrop-filter: blur(6px);
}

.chip.lime {
	color: #000;
	background: #f7f7f8;
	border: none;
}

h1 {
	margin: 0;
	font-size: clamp(2.2rem, 4.6vw, 3.6rem);
	line-height: 1.02;
	font-weight: 800;
	letter-spacing: -0.03em;
	color: var(--color-contrast);
	overflow-wrap: anywhere;
}

p {
	margin: 0.6rem 0 1.5rem;
	color: rgba(230, 238, 225, 0.8);
}

.hero-actions {
	display: flex;
	flex-wrap: wrap;
	align-items: center;
	gap: 0.8rem;
}

.play {
	display: inline-flex;
	align-items: center;
	gap: 0.7rem;
	padding: 1rem 2.3rem 1rem 1.9rem;
	border: none;
	border-radius: 999px;
	font-size: 1.25rem;
	font-weight: 800;
	letter-spacing: 0.03em;
	color: #000;
	background: #f7f7f8;
	cursor: pointer;
	animation: play-pulse 2.4s ease-in-out infinite;
	transition: transform 0.5s var(--spring-strong);
}

.play :deep(svg) {
	width: 22px;
	height: 22px;
}

.play:hover:not(:disabled) {
	transform: scale(1.07) rotate(-1.5deg);
}

.play:active:not(:disabled) {
	transform: scale(0.92);
	transition-duration: 0.08s;
}

.play.playing {
	background: var(--color-red, #ff496e);
	animation: none;
}

.play.loading {
	opacity: 0.85;
	cursor: progress;
	animation: none;
}

.play.launching {
	animation: launch 0.9s var(--spring) both;
}

@keyframes play-pulse {
	0%,
	100% {
		box-shadow:
			0 0 0 0 rgba(255, 255, 255, 0.25),
			0 10px 30px -10px rgba(255, 255, 255, 0.25);
	}
	50% {
		box-shadow:
			0 0 0 10px rgba(255, 255, 255, 0),
			0 10px 36px -8px rgba(255, 255, 255, 0.35);
	}
}

@keyframes launch {
	30% {
		transform: scale(0.85);
	}
	60% {
		transform: scale(1.15);
	}
	100% {
		transform: scale(1);
	}
}

.ghost {
	display: inline-flex;
	align-items: center;
	gap: 0.45rem;
	padding: 0.8rem 1.25rem;
	border-radius: 999px;
	font-weight: 600;
	color: var(--color-contrast);
	background: rgba(255, 255, 255, 0.07);
	border: 1px solid rgba(255, 255, 255, 0.14);
	backdrop-filter: blur(8px);
	cursor: pointer;
	transition:
		transform 0.45s var(--spring),
		background 0.2s;
}

.ghost :deep(svg) {
	width: 18px;
	height: 18px;
}

.ghost:hover {
	transform: translateY(-3px) scale(1.04);
	background: rgba(255, 255, 255, 0.12);
}

.ghost:active {
	transform: scale(0.93);
	transition-duration: 0.08s;
}

@media (max-width: 900px) {
	.hero-icon {
		display: none;
	}
}

@media (prefers-reduced-motion: reduce) {
	.hero,
	.play,
	.play.launching {
		animation: none;
	}
	.hero-art,
	.hero-icon,
	.play,
	.ghost {
		transition: none;
	}
}
</style>
