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
			'flex-col items-start justify-end gap-3 rounded-[20px] p-3': !compactMode,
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
/* Ouro: big cards become full-bleed artwork cards with springy hover */
.ouro-card {
	transition:
		transform 0.55s cubic-bezier(0.18, 1.9, 0.5, 1),
		border-color 0.25s,
		box-shadow 0.3s,
		filter 0.2s;
}

.ouro-card:hover {
	border-color: rgba(255, 255, 255, 0.16);
}

.ouro-card--art {
	aspect-ratio: 4 / 5;
	padding: 0 !important;
	justify-content: flex-end !important;
	border-radius: 22px !important;
	isolation: isolate;
}

.ouro-card--art:hover {
	transform: translateY(-6px) rotate(-1deg) scale(1.03);
	border-color: rgba(255, 255, 255, 0.2);
	box-shadow: 0 18px 40px -16px rgba(0, 0, 0, 0.9);
}

.ouro-card--art:active {
	transform: scale(0.96);
	transition-duration: 0.1s;
}

.ouro-card--art > div:first-child {
	position: absolute;
	inset: 0;
	min-width: 0;
	aspect-ratio: auto;
	border-radius: 0;
	z-index: 0;
}

.ouro-card--art > div:first-child :deep(img) {
	width: 100%;
	height: 100%;
	object-fit: cover;
	border-radius: 0 !important;
	transition: transform 0.8s cubic-bezier(0.34, 1.56, 0.64, 1);
}

.ouro-card--art:hover > div:first-child :deep(img) {
	transform: scale(1.1) rotate(1deg);
}

.ouro-card--art > div:first-child::after {
	content: '';
	position: absolute;
	inset: 0;
	pointer-events: none;
	background: linear-gradient(0deg, rgba(0, 0, 0, 0.92) 6%, rgba(0, 0, 0, 0.25) 50%, transparent 75%);
}

.ouro-card--art > div:first-child > :deep(div:last-child) {
	z-index: 2;
}

.ouro-card--art > div:nth-child(2) {
	position: relative;
	z-index: 1;
	padding: 0 4.25rem 1rem 1rem;
}

.ouro-card--art > div:nth-child(2) p:first-child {
	font-size: 1.05rem;
	font-weight: 700;
}

@media (prefers-reduced-motion: reduce) {
	.ouro-card,
	.ouro-card--art > div:first-child :deep(img) {
		transition: none;
	}
	.ouro-card--art:hover {
		transform: none;
	}
}
</style>
