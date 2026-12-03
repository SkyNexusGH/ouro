<script setup lang="ts">
import { injectNotificationManager } from '@modrinth/ui'
import { ref } from 'vue'

import {
	type BackgroundMode,
	backgroundMode,
	customBackgroundUrl,
	OURO_THEMES,
	type OuroTheme,
	saveCustomBackground,
	themeId,
} from '@/helpers/ouro-theme'

withDefaults(defineProps<{ showBackground?: boolean }>(), { showBackground: true })

const { handleError } = injectNotificationManager()
const fileInput = ref<HTMLInputElement | null>(null)
const MAX_BACKGROUND_BYTES = 25 * 1024 * 1024

function previewStyle(theme: OuroTheme) {
	const tint = (base: string, amount: number) =>
		theme.tint ? `color-mix(in srgb, ${base} ${100 - amount}%, ${theme.tint})` : base
	return {
		'--p-accent': theme.accent,
		'--p-gradient': `linear-gradient(90deg, ${theme.accent}, ${theme.accentPale})`,
		'--p-surface': tint('#0e0e12', 11),
		'--p-raised': tint('#16161b', 13),
		'--p-bg': tint('#040405', 4),
	}
}

const backgroundOptions: { value: BackgroundMode; label: string; description: string }[] = [
	{ value: 'instance', label: 'Instance art', description: 'A soft glow from your last-played instance on Home' },
	{ value: 'none', label: 'None', description: 'Plain black' },
	{ value: 'image', label: 'Custom image', description: 'Your own picture behind everything' },
]

function chooseBackground(mode: BackgroundMode) {
	if (mode === 'image' && !customBackgroundUrl.value) {
		fileInput.value?.click()
		return
	}
	backgroundMode.value = mode
}

async function onFileChosen(event: Event) {
	const input = event.target as HTMLInputElement
	const file = input.files?.[0]
	input.value = ''
	if (!file) return
	if (!file.type.startsWith('image/')) {
		handleError(new Error('Please choose an image file (PNG, JPG, WebP, or GIF).'))
		return
	}
	if (file.size > MAX_BACKGROUND_BYTES) {
		handleError(new Error('That image is too big. Please choose one under 25 MB.'))
		return
	}
	await saveCustomBackground(file).catch(handleError)
}
</script>

<template>
	<div class="flex flex-col gap-8">
		<section class="flex flex-col gap-4">
			<div class="flex flex-col gap-1">
				<p class="ouro-eyebrow">Theme</p>
				<h2 class="m-0 text-xl font-semibold tracking-tight text-contrast">Pick your look</h2>
			</div>
			<div class="theme-grid" role="radiogroup" aria-label="Theme">
				<button
					v-for="theme in OURO_THEMES"
					:key="theme.id"
					type="button"
					role="radio"
					:aria-checked="themeId === theme.id"
					class="theme-card"
					:class="{ selected: themeId === theme.id }"
					:style="previewStyle(theme)"
					@click="themeId = theme.id"
				>
					<span class="preview" aria-hidden="true">
						<span class="preview-panel">
							<span class="preview-line wide" />
							<span class="preview-line" />
							<span class="preview-pill" />
						</span>
						<span class="preview-dock">
							<span class="preview-icon active" />
							<span class="preview-icon" />
							<span class="preview-icon" />
						</span>
						<span class="preview-bar" />
					</span>
					<span class="flex items-center gap-2">
						<span class="dot" aria-hidden="true" />
						<span class="font-semibold text-contrast">{{ theme.name }}</span>
					</span>
					<span class="text-left text-sm text-secondary">{{ theme.description }}</span>
				</button>
			</div>
		</section>

		<section v-if="showBackground" class="flex flex-col gap-4">
			<div class="flex flex-col gap-1">
				<p class="ouro-eyebrow">Background</p>
				<h2 class="m-0 text-xl font-semibold tracking-tight text-contrast">
					What’s behind the app
				</h2>
			</div>
			<div class="bg-grid" role="radiogroup" aria-label="Background">
				<button
					v-for="option in backgroundOptions"
					:key="option.value"
					type="button"
					role="radio"
					:aria-checked="backgroundMode === option.value"
					class="bg-option"
					:class="{ selected: backgroundMode === option.value }"
					@click="chooseBackground(option.value)"
				>
					<span
						class="bg-preview"
						:class="`bg-preview--${option.value}`"
						:style="
							option.value === 'image' && customBackgroundUrl
								? { backgroundImage: `url(${customBackgroundUrl})` }
								: undefined
						"
						aria-hidden="true"
					/>
					<span class="font-semibold text-contrast">{{ option.label }}</span>
					<span class="text-sm text-secondary">{{ option.description }}</span>
				</button>
			</div>
			<button
				v-if="customBackgroundUrl"
				type="button"
				class="change-image self-start"
				@click="fileInput?.click()"
			>
				Change image…
			</button>
			<input
				ref="fileInput"
				type="file"
				accept="image/png,image/jpeg,image/webp,image/gif"
				class="hidden"
				@change="onFileChosen"
			/>
		</section>
	</div>
</template>

<style scoped>
.theme-grid {
	display: grid;
	grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
	gap: 0.9rem;
}

.theme-card {
	display: flex;
	flex-direction: column;
	gap: 0.55rem;
	padding: 0.7rem 0.7rem 0.9rem;
	border-radius: 20px;
	text-align: left;
	cursor: pointer;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
	box-shadow: var(--ouro-card-shadow);
	color: inherit;
	font: inherit;
	transition:
		transform 0.45s cubic-bezier(0.22, 1, 0.36, 1),
		border-color 0.2s;
}

.theme-card:hover {
	transform: translateY(-3px);
	border-color: rgba(255, 255, 255, 0.18);
}

.theme-card:focus-visible {
	outline: 2px solid var(--p-accent);
	outline-offset: 2px;
}

.theme-card.selected {
	border-color: var(--p-accent);
	box-shadow:
		var(--ouro-card-shadow),
		0 0 0 1px var(--p-accent);
}

.preview {
	position: relative;
	display: block;
	height: 96px;
	border-radius: 14px;
	overflow: hidden;
	background: var(--p-bg);
	border: 1px solid rgba(255, 255, 255, 0.06);
}

.preview-panel {
	position: absolute;
	left: 10px;
	top: 10px;
	right: 10px;
	display: flex;
	flex-direction: column;
	gap: 5px;
	padding: 8px;
	border-radius: 10px;
	background: var(--p-surface);
}

.preview-line {
	height: 5px;
	width: 45%;
	border-radius: 99px;
	background: rgba(255, 255, 255, 0.25);
}

.preview-line.wide {
	width: 70%;
	background: rgba(255, 255, 255, 0.55);
}

.preview-pill {
	height: 9px;
	width: 34%;
	margin-top: 2px;
	border-radius: 99px;
	background: #f7f7f8;
}

.preview-dock {
	position: absolute;
	left: 50%;
	bottom: 8px;
	display: flex;
	gap: 4px;
	padding: 4px 6px;
	border-radius: 8px;
	background: var(--p-raised);
	transform: translateX(-50%);
}

.preview-icon {
	width: 8px;
	height: 8px;
	border-radius: 3px;
	background: rgba(255, 255, 255, 0.3);
}

.preview-icon.active {
	background: var(--p-accent);
	box-shadow: 0 0 6px var(--p-accent);
}

.preview-bar {
	position: absolute;
	left: 10px;
	bottom: 30px;
	width: 40%;
	height: 4px;
	border-radius: 99px;
	background: var(--p-gradient);
}

.dot {
	width: 10px;
	height: 10px;
	border-radius: 50%;
	background: var(--p-gradient);
}

.bg-grid {
	display: grid;
	grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
	gap: 0.9rem;
}

.bg-option {
	display: flex;
	flex-direction: column;
	gap: 0.35rem;
	padding: 0.7rem 0.7rem 0.9rem;
	border-radius: 20px;
	text-align: left;
	cursor: pointer;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
	color: inherit;
	font: inherit;
	transition: border-color 0.2s;
}

.bg-option:hover {
	border-color: rgba(255, 255, 255, 0.18);
}

.bg-option.selected {
	border-color: var(--color-brand);
	box-shadow: 0 0 0 1px var(--color-brand);
}

.bg-option:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.bg-preview {
	display: block;
	height: 64px;
	margin-bottom: 0.3rem;
	border-radius: 12px;
	border: 1px solid rgba(255, 255, 255, 0.06);
	background-size: cover;
	background-position: center;
}

.bg-preview--instance {
	background:
		radial-gradient(70% 90% at 30% 20%, rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.35), transparent 70%),
		#040405;
}

.bg-preview--none {
	background: #000;
}

.bg-preview--image {
	background-color: #121217;
	background-image: repeating-linear-gradient(
		45deg,
		rgba(255, 255, 255, 0.05) 0 8px,
		transparent 8px 16px
	);
}

.change-image {
	padding: 0.45rem 1rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.12);
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
	font: inherit;
	font-weight: 600;
	cursor: pointer;
}

@media (prefers-reduced-motion: reduce) {
	.theme-card {
		transition: border-color 0.2s;
	}
	.theme-card:hover {
		transform: none;
	}
}
</style>
