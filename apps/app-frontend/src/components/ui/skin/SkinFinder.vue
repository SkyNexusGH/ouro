<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { onBeforeUnmount, ref } from 'vue'

type FoundSkinFile = { path: string; file_name: string; modified_ms: number }

const props = defineProps<{ disabled?: boolean }>()
const emit = defineEmits<{ add: [path: string] }>()

// Sites are only opened in the user's own browser; Ouro never fetches from them.
const SITES = [
	{ name: 'NameMC', note: 'Trending skins', url: 'https://namemc.com/minecraft-skins/trending' },
	{ name: 'The Skindex', note: 'Huge community library', url: 'https://www.minecraftskins.com/' },
	{ name: 'Planet Minecraft', note: 'Skins from creators', url: 'https://www.planetminecraft.com/skins/' },
]

const WATCH_MINUTES = 15
const POLL_MS = 2000

const open = ref(false)
const watching = ref(false)
const found = ref<FoundSkinFile[]>([])
const dismissed = ref<Set<string>>(new Set())
let since = 0
let pollTimer: ReturnType<typeof setInterval> | undefined
let stopTimer: ReturnType<typeof setTimeout> | undefined

async function poll() {
	try {
		const files = await invoke<FoundSkinFile[]>('plugin:github|ouro_find_recent_skin_downloads', {
			sinceMs: since,
		})
		found.value = files.filter((f) => !dismissed.value.has(f.path))
	} catch {
		// Downloads folder unavailable; keep quiet and try again next tick.
	}
}

function startWatching() {
	if (!watching.value) since = Date.now() - 2000
	watching.value = true
	clearInterval(pollTimer)
	clearTimeout(stopTimer)
	pollTimer = setInterval(poll, POLL_MS)
	stopTimer = setTimeout(stopWatching, WATCH_MINUTES * 60 * 1000)
}

function stopWatching() {
	watching.value = false
	clearInterval(pollTimer)
	clearTimeout(stopTimer)
}

async function openSite(url: string) {
	open.value = false
	startWatching()
	await openUrl(url)
}

function add(file: FoundSkinFile) {
	dismiss(file)
	emit('add', file.path)
}

function dismiss(file: FoundSkinFile) {
	dismissed.value = new Set(dismissed.value).add(file.path)
	found.value = found.value.filter((f) => f.path !== file.path)
}

onBeforeUnmount(stopWatching)
</script>

<template>
	<section class="skin-finder" :class="{ disabled: props.disabled }">
		<div class="flex flex-wrap items-center justify-between gap-3">
			<div class="flex min-w-0 flex-col gap-0.5">
				<p class="ouro-eyebrow">Find skins</p>
				<p class="m-0 text-sm text-secondary">
					<template v-if="watching">
						Watching your Downloads folder. Download a skin and it’ll show up here.
					</template>
					<template v-else>
						Browse a skin site in your browser, download one, and Ouro will offer to add it.
					</template>
				</p>
			</div>
			<div class="flex items-center gap-2">
				<button v-if="watching" type="button" class="finder-btn" @click="stopWatching">
					Stop watching
				</button>
				<div class="relative">
					<button
						type="button"
						class="finder-btn primary"
						:aria-expanded="open"
						:disabled="props.disabled"
						@click="open = !open"
					>
						Browse skin sites
					</button>
					<div v-if="open" class="site-menu" role="menu">
						<button
							v-for="site in SITES"
							:key="site.url"
							type="button"
							role="menuitem"
							class="site-item"
							@click="openSite(site.url)"
						>
							<span class="font-semibold text-contrast">{{ site.name }}</span>
							<span class="text-sm text-secondary">{{ site.note }}</span>
						</button>
					</div>
				</div>
			</div>
		</div>

		<ul v-if="found.length" class="found-list">
			<li v-for="file in found" :key="file.path" class="found-item">
				<span class="watch-dot" aria-hidden="true" />
				<span class="min-w-0 flex-1 truncate text-contrast" :title="file.path">
					{{ file.file_name }}
				</span>
				<button type="button" class="finder-btn primary" @click="add(file)">Add skin</button>
				<button type="button" class="finder-btn" @click="dismiss(file)">Ignore</button>
			</li>
		</ul>
	</section>
</template>

<style scoped>
.skin-finder {
	display: flex;
	flex-direction: column;
	gap: 0.85rem;
	margin-bottom: 1rem;
	padding: 1rem 1.1rem;
	border-radius: 20px;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
	box-shadow: var(--ouro-card-shadow);
}

.skin-finder.disabled {
	opacity: 0.6;
}

.finder-btn {
	padding: 0.45rem 1rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.12);
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
	font: inherit;
	font-size: 0.9rem;
	font-weight: 600;
	white-space: nowrap;
	cursor: pointer;
	transition: transform 0.3s cubic-bezier(0.22, 1, 0.36, 1);
}

.finder-btn.primary {
	background: #f7f7f8;
	border-color: transparent;
	color: #000;
}

.finder-btn:hover:not(:disabled) {
	transform: translateY(-1px);
}

.finder-btn:disabled {
	opacity: 0.5;
	cursor: not-allowed;
}

.finder-btn:focus-visible,
.site-item:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.site-menu {
	position: absolute;
	right: 0;
	top: calc(100% + 0.5rem);
	z-index: 30;
	display: flex;
	flex-direction: column;
	min-width: 230px;
	padding: 0.4rem;
	border-radius: 16px;
	background: #0e0e12;
	border: 1px solid rgba(255, 255, 255, 0.1);
	box-shadow: 0 20px 40px -12px rgba(0, 0, 0, 0.9);
}

.site-item {
	display: flex;
	flex-direction: column;
	align-items: flex-start;
	gap: 0.1rem;
	padding: 0.6rem 0.75rem;
	border: none;
	border-radius: 11px;
	background: transparent;
	font: inherit;
	text-align: left;
	cursor: pointer;
}

.site-item:hover {
	background: rgba(255, 255, 255, 0.06);
}

.found-list {
	display: flex;
	flex-direction: column;
	gap: 0.5rem;
	margin: 0;
	padding: 0;
	list-style: none;
}

.found-item {
	display: flex;
	align-items: center;
	gap: 0.6rem;
	padding: 0.55rem 0.6rem 0.55rem 0.8rem;
	border-radius: 14px;
	background: rgba(255, 255, 255, 0.04);
	border: 1px solid rgba(255, 255, 255, 0.07);
}

.watch-dot {
	width: 8px;
	height: 8px;
	flex-shrink: 0;
	border-radius: 50%;
	background: var(--color-brand);
	box-shadow: 0 0 8px rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.6);
}
</style>
