<script setup lang="ts">
import { Avatar, truncatedTooltip } from '@modrinth/ui'
import { computed, ref } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useImageThumbnail } from '@/composables/use-image-thumbnail'
import type { LibraryInstance } from '@/features/library/library-instance'
import { getInstanceIconUrl } from '@/helpers/instance'

const props = withDefaults(
	defineProps<{
		instance: LibraryInstance
		selected?: boolean
		dimmed?: boolean
	}>(),
	{
		selected: false,
		dimmed: false,
	},
)

const localIcon = computed(() => {
	const path = props.instance.icon_path
	return path && !/^https?:/.test(path) && !path.toLowerCase().endsWith('.svg') ? path : undefined
})
const appSettings = useAppSettings()
const compactMode = computed(() => appSettings.compactInstanceCards)
const thumbnail = useImageThumbnail(
	localIcon,
	() => (compactMode.value ? 96 : 384),
	() => ('modified' in props.instance ? String(props.instance.modified) : ''),
)
const iconSrc = computed(() =>
	localIcon.value ? thumbnail.value : getInstanceIconUrl(props.instance.icon_path),
)

const nameRef = ref<HTMLElement | null>(null)
const versionRef = ref<HTMLElement | null>(null)
</script>

<template>
	<div
		class="ouro-card relative flex w-full min-w-0 select-none overflow-clip border border-solid bg-surface-3 text-left transition-[background-color,border-color,filter]"
		:class="{
			'ouro-card--art': !compactMode,
			'flex-row items-center justify-start gap-2.5 rounded-xl p-2.5': compactMode,
			'flex-col items-stretch justify-start rounded-[20px]': !compactMode,
			'[border-color:color-mix(in_srgb,var(--color-text-primary)_40%,transparent)] brightness-110':
				selected,
			'border-surface-4': !selected,
		}"
	>
		<div
			class="relative flex shrink-0 items-center max-w-full overflow-clip"
			:class="[
				compactMode ? 'size-10 rounded-lg' : 'aspect-square min-w-full rounded-2xl',
				{ 'bg-surface-1': dimmed },
			]"
		>
			<img
				v-if="!compactMode && iconSrc"
				:src="iconSrc"
				alt=""
				aria-hidden="true"
				class="ouro-card__glow"
			/>
			<Avatar
				class="pointer-events-none outline-none"
				:class="[compactMode ? '!rounded-lg' : '!rounded-2xl', { 'opacity-25': dimmed }]"
				size="100%"
				:src="iconSrc"
				cache-icon
				loading="lazy"
				:tint-by="instance.id"
				alt=""
				no-shadow
				pad-transparent-corners
			/>
			<slot name="icon-overlay" :compact="compactMode" />
			<slot name="loading" :compact="compactMode" />
			<div
				class="absolute z-[1] flex items-center justify-center"
				:class="compactMode ? 'inset-0' : 'bottom-1.5 right-1.5 size-12'"
			>
				<slot name="leading" :compact="compactMode" />
			</div>
		</div>
		<div
			class="flex min-w-0 w-full flex-col items-start justify-center gap-1 px-0.5"
			:class="{ 'pr-10': compactMode }"
		>
			<p
				ref="nameRef"
				v-tooltip="truncatedTooltip(nameRef, instance.name)"
				class="m-0 w-full truncate text-base font-semibold leading-5 text-contrast"
			>
				{{ instance.name }}
			</p>
			<p
				ref="versionRef"
				v-tooltip="truncatedTooltip(versionRef, `${instance.loader} ${instance.game_version}`)"
				class="m-0 w-full truncate text-sm font-medium capitalize leading-[18px] text-primary"
			>
				{{ instance.loader }} {{ instance.game_version }}
			</p>
		</div>
		<slot name="overlay" :compact="compactMode" />
	</div>
</template>

<style scoped>
/* Ouro: instance cards. Icon shown whole and centered on a soft glow of its own
   colors; name and version in their own strip below. Motion eases to a stop. */
.ouro-card {
	transition:
		transform 0.35s cubic-bezier(0.22, 1, 0.36, 1),
		border-color 0.2s,
		box-shadow 0.3s,
		filter 0.2s;
}

.ouro-card--art {
	padding: 0 !important;
	gap: 0 !important;
	border-radius: 22px !important;
	background: var(--ouro-card-bg) !important;
	border-color: var(--ouro-card-border) !important;
	box-shadow: var(--ouro-card-shadow);
	isolation: isolate;
}

.ouro-card--art:hover {
	transform: translateY(-4px);
	border-color: rgba(255, 255, 255, 0.18) !important;
}

.ouro-card--art:active {
	transform: translateY(-1px) scale(0.985);
	transition-duration: 0.1s;
}

/* icon area */
.ouro-card--art > div:first-child {
	position: relative;
	display: grid;
	place-items: center;
	width: 100%;
	min-width: 0 !important;
	aspect-ratio: 5 / 4 !important;
	border-radius: 0 !important;
	overflow: hidden;
	background: #050506;
}

.ouro-card__glow {
	position: absolute;
	inset: -20%;
	width: 140%;
	height: 140%;
	object-fit: cover;
	filter: blur(28px) saturate(1.4) brightness(0.6);
	opacity: 0.85;
	pointer-events: none;
}

.ouro-card--art > div:first-child > :deep(.avatar) {
	position: relative;
	width: 54% !important;
	height: auto !important;
	min-width: 0 !important;
	min-height: 0 !important;
	aspect-ratio: 1;
	background: transparent !important;
	outline: none !important;
	padding: 0 !important;
	border-radius: 18% !important;
	object-fit: contain;
	filter: drop-shadow(0 10px 18px rgba(0, 0, 0, 0.55));
	transition: transform 0.35s cubic-bezier(0.22, 1, 0.36, 1);
}

.ouro-card--art:hover > div:first-child > :deep(.avatar) {
	transform: scale(1.05);
}

.ouro-card--art > div:first-child > :deep(div:last-child) {
	z-index: 2;
}

/* name + version strip */
.ouro-card--art > div:nth-child(2) {
	position: relative;
	gap: 0.15rem !important;
	padding: 0.75rem 1rem 0.9rem !important;
	border-top: 1px solid rgba(255, 255, 255, 0.06);
}

.ouro-card--art > div:nth-child(2) p:first-child {
	font-size: 1rem;
	font-weight: 600;
}

.ouro-card--art > div:nth-child(2) p:nth-child(2) {
	color: var(--color-text-tertiary, #85858f);
}

@media (prefers-reduced-motion: reduce) {
	.ouro-card,
	.ouro-card--art > div:first-child > :deep(.avatar) {
		transition: none;
	}
	.ouro-card--art:hover {
		transform: none;
	}
}
</style>
