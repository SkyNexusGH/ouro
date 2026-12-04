<script setup lang="ts">
import { FolderOpenIcon, PlayIcon, SpinnerIcon, SquareIcon } from '@modrinth/assets'
import dayjs from 'dayjs'
import relativeTime from 'dayjs/plugin/relativeTime'
import { computed, watch } from 'vue'

import OuroMark from '@/components/ui/OuroMark.vue'
import { useInstanceActions } from '@/features/instances/use-instance-actions'
import { getInstanceIconUrl } from '@/helpers/instance'
import { setBackdropImage } from '@/helpers/ouro-backdrop'
import type { GameInstance } from '@/helpers/types'

dayjs.extend(relativeTime)

const props = defineProps<{ instance: GameInstance }>()

const actions = useInstanceActions(() => props.instance)

const iconUrl = computed(() => getInstanceIconUrl(props.instance.icon_path))
watch(iconUrl, (url) => setBackdropImage(url), { immediate: true })

const loaderName = computed(() => {
	const loader = props.instance.loader
	return loader === 'neoforge' ? 'NeoForge' : loader.charAt(0).toUpperCase() + loader.slice(1)
})

const lastPlayedText = computed(() =>
	props.instance.last_played
		? `Last played ${dayjs(props.instance.last_played).fromNow()}`
		: 'Never played yet. Time for a first adventure!',
)

const playtime = computed(() => {
	const seconds =
		(props.instance.submitted_time_played ?? 0) + (props.instance.recent_time_played ?? 0)
	if (seconds < 60) return '0m'
	const hours = seconds / 3600
	return hours >= 1 ? `${Math.round(hours)}h` : `${Math.round(seconds / 60)}m`
})

const buttonState = computed(() => {
	if (actions.playing.value) return 'playing'
	if (actions.installing.value || actions.modLoading.value) return 'loading'
	return 'ready'
})

async function onPlay(event: MouseEvent) {
	if (actions.playing.value) await actions.stop(event)
	else await actions.play(event)
}
</script>

<template>
	<section class="hero" :aria-label="`Selected instance: ${instance.name}`">
		<Transition name="art-fade">
			<div :key="instance.id" class="hero-art" :class="{ 'no-icon': !iconUrl }">
				<img v-if="iconUrl" :src="iconUrl" alt="" />
			</div>
		</Transition>
		<div class="shade" />
		<OuroMark class="watermark" />

		<div :key="instance.id" class="hero-body">
			<div class="eyebrow">{{ loaderName }} {{ instance.game_version }}</div>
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
					{{
						buttonState === 'playing' ? 'STOP' : buttonState === 'loading' ? 'LAUNCHING' : 'PLAY'
					}}
				</button>
				<button class="ghost" @click="actions.seeInstance()">Manage</button>
				<button class="ghost round" aria-label="Open folder" @click="actions.openFolder()">
					<FolderOpenIcon aria-hidden="true" />
				</button>
			</div>
		</div>

		<div class="stats">
			<div>
				<b>{{ playtime }}</b
				><span>played</span>
			</div>
			<div>
				<b>{{ instance.game_version }}</b
				><span>version</span>
			</div>
		</div>
	</section>
</template>

<style scoped>
.hero {
	--ease: cubic-bezier(0.22, 1, 0.36, 1);
	position: relative;
	height: clamp(420px, 62vh, 560px);
	overflow: hidden;
	isolation: isolate;
}

.hero-art {
	position: absolute;
	inset: -60px;
	z-index: -3;
}

.hero-art img {
	width: 100%;
	height: 100%;
	object-fit: cover;
	filter: blur(36px) saturate(1.5) brightness(0.8);
	transform: scale(1.15);
}

.hero-art.no-icon {
	background:
		radial-gradient(
			60% 70% at 75% 30%,
			rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.22),
			transparent 70%
		),
		linear-gradient(160deg, #0b0c0b, #131513 55%, #1a1d1a);
}

.shade {
	position: absolute;
	inset: 0;
	z-index: -2;
	background:
		linear-gradient(
			0deg,
			#000 0%,
			rgba(0, 0, 0, 0.8) 20%,
			rgba(0, 0, 0, 0.3) 60%,
			rgba(0, 0, 0, 0.35) 100%
		),
		linear-gradient(90deg, rgba(0, 0, 0, 0.75), transparent 60%);
}

.watermark {
	position: absolute;
	z-index: -1;
	right: -6rem;
	top: -3rem;
	width: 34rem;
	height: 34rem;
	opacity: 0.05;
	pointer-events: none;
}

.watermark :deep(svg) {
	width: 100%;
	height: 100%;
}

.hero-body {
	position: absolute;
	left: 3.5rem;
	bottom: 3.5rem;
	max-width: 42rem;
	animation: body-in 0.6s var(--ease) both;
}

@keyframes body-in {
	from {
		opacity: 0;
		transform: translateY(10px);
	}
	to {
		opacity: 1;
		transform: none;
	}
}

.eyebrow {
	font-size: 0.72rem;
	font-weight: 700;
	letter-spacing: 0.16em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f);
}

h1 {
	margin: 0.6rem 0 0.8rem;
	font-size: clamp(2.6rem, 5.4vw, 4.2rem);
	line-height: 0.98;
	font-weight: 800;
	letter-spacing: -0.03em;
	color: var(--color-contrast);
	overflow-wrap: anywhere;
}

p {
	margin: 0;
	color: rgba(230, 238, 225, 0.75);
	font-size: 0.9rem;
}

.hero-actions {
	display: flex;
	flex-wrap: wrap;
	align-items: center;
	gap: 0.6rem;
	margin-top: 1.4rem;
}

.play {
	display: inline-flex;
	align-items: center;
	gap: 0.6rem;
	height: 3.4rem;
	padding: 0 2rem;
	border: none;
	border-radius: 999px;
	font-size: 1.05rem;
	font-weight: 800;
	letter-spacing: 0.06em;
	color: #000;
	background: #f7f7f8;
	cursor: pointer;
	transition: box-shadow 0.25s var(--ease);
}

.play :deep(svg) {
	width: 18px;
	height: 18px;
}

.play:hover:not(:disabled) {
	box-shadow: 0 0 0 5px rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.25);
}

.play.playing {
	background: var(--color-red, #ff496e);
}

.play.loading {
	opacity: 0.85;
	cursor: progress;
}

.ghost {
	display: inline-flex;
	align-items: center;
	justify-content: center;
	gap: 0.45rem;
	height: 3.4rem;
	padding: 0 1.4rem;
	border-radius: 999px;
	font-weight: 700;
	color: var(--color-contrast);
	background: rgba(255, 255, 255, 0.06);
	border: 1px solid rgba(255, 255, 255, 0.12);
	backdrop-filter: blur(8px);
	cursor: pointer;
	transition: background 0.2s var(--ease);
}

.ghost.round {
	width: 3.4rem;
	padding: 0;
}

.ghost :deep(svg) {
	width: 18px;
	height: 18px;
}

.ghost:hover {
	background: rgba(255, 255, 255, 0.12);
}

.stats {
	position: absolute;
	right: 3.5rem;
	bottom: 3.9rem;
	display: flex;
	gap: 1.8rem;
	text-align: right;
}

.stats b {
	display: block;
	font-size: 1.5rem;
	color: var(--color-contrast);
}

.stats span {
	font-size: 0.75rem;
	color: var(--color-text-tertiary, #85858f);
}

.art-fade-enter-active,
.art-fade-leave-active {
	transition: opacity 0.6s var(--ease);
}

.art-fade-enter-from,
.art-fade-leave-to {
	opacity: 0;
}

@media (max-width: 900px) {
	.stats {
		display: none;
	}
}

@media (prefers-reduced-motion: reduce) {
	.hero-body {
		animation: none;
	}
	.art-fade-enter-active,
	.art-fade-leave-active,
	.play,
	.ghost {
		transition: none;
	}
}
</style>
