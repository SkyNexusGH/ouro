<script setup lang="ts">
import { injectNotificationManager } from '@modrinth/ui'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, onMounted, ref, watch } from 'vue'

import {
	type CfProject,
	type CfSearchResults,
	type CfSort,
	cfClassForProjectType,
	curseforgeAvailable,
	curseforgeConvertModpack,
	curseforgeInstall,
	curseforgeSearch,
} from '@/helpers/curseforge'
import { addBlockedCurseForgeFiles } from '@/helpers/curseforge-blocked'
import { install_create_modpack_instance } from '@/helpers/install'
import { list as listInstances } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'

const props = defineProps<{
	projectType: string
	instance: GameInstance | null
}>()

const { addNotification, handleError } = injectNotificationManager()

const PAGE_SIZE = 20

const available = ref<boolean | null>(null)
const query = ref('')
const sort = ref<CfSort>('relevance')
const page = ref(0)
const loading = ref(false)
const results = ref<CfSearchResults | null>(null)
const errorMessage = ref<string | null>(null)
const installing = ref<Set<number>>(new Set())

const instances = ref<GameInstance[]>([])
const chosenInstanceId = ref<string>('')
const targetInstance = computed<GameInstance | null>(
	() => props.instance ?? instances.value.find((i) => i.id === chosenInstanceId.value) ?? null,
)

const cfClass = computed(() => cfClassForProjectType(props.projectType))
const isModpack = computed(() => cfClass.value === 'modpack')
const totalPages = computed(() =>
	results.value ? Math.max(1, Math.ceil(results.value.total / PAGE_SIZE)) : 1,
)

const sortOptions: { value: CfSort; label: string }[] = [
	{ value: 'relevance', label: 'Relevance' },
	{ value: 'downloads', label: 'Downloads' },
	{ value: 'updated', label: 'Recently updated' },
	{ value: 'newest', label: 'Newest' },
]

function formatDownloads(n: number): string {
	if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`
	if (n >= 1_000) return `${(n / 1_000).toFixed(1)}K`
	return String(n)
}

let searchToken = 0
async function runSearch() {
	if (!available.value || !cfClass.value) return
	const token = ++searchToken
	loading.value = true
	errorMessage.value = null
	try {
		const data = await curseforgeSearch({
			query: query.value || undefined,
			class: cfClass.value,
			gameVersion: targetInstance.value?.game_version,
			loader:
				targetInstance.value && targetInstance.value.loader !== 'vanilla'
					? targetInstance.value.loader
					: undefined,
			sort: sort.value,
			index: page.value * PAGE_SIZE,
			pageSize: PAGE_SIZE,
		})
		if (token === searchToken) results.value = data
	} catch (error) {
		if (token === searchToken) errorMessage.value = String((error as Error)?.message ?? error)
	} finally {
		if (token === searchToken) loading.value = false
	}
}

let debounce: ReturnType<typeof setTimeout> | undefined
watch(query, () => {
	clearTimeout(debounce)
	debounce = setTimeout(() => {
		page.value = 0
		runSearch()
	}, 300)
})
watch([sort, () => props.projectType, targetInstance], () => {
	page.value = 0
	runSearch()
})
watch(page, runSearch)

async function install(project: CfProject) {
	const instance = targetInstance.value
	if (!instance) return
	installing.value = new Set(installing.value).add(project.id)
	try {
		const report = await curseforgeInstall(instance.id, project.id)
		if (report.installed.length > 0) {
			addNotification({
				type: 'success',
				title: `Installed ${project.name}`,
				text:
					report.installed.length > 1
						? `Added ${report.installed.length} files (including required dependencies) to ${instance.name}.`
						: `Added to ${instance.name}.`,
			})
		}
		if (report.missing_dependencies.length > 0) {
			addNotification({
				type: 'warning',
				title: 'Some dependencies are missing',
				text: `No compatible file found for: ${report.missing_dependencies.join(', ')}.`,
			})
		}
		if (report.blocked.length > 0) {
			addBlockedCurseForgeFiles(report.blocked)
		}
	} catch (error) {
		handleError(error as Error)
	} finally {
		const next = new Set(installing.value)
		next.delete(project.id)
		installing.value = next
	}
}

async function installModpack(project: CfProject) {
	installing.value = new Set(installing.value).add(project.id)
	try {
		const converted = await curseforgeConvertModpack(project.id)
		if (converted.blocked.length > 0) {
			addBlockedCurseForgeFiles(converted.blocked)
		}
		await install_create_modpack_instance({ type: 'fromFile', path: converted.mrpack_path })
		addNotification({
			type: 'success',
			title: `Installing ${converted.name}`,
			text:
				converted.blocked.length > 0
					? `A new instance is being created. ${converted.blocked.length} file(s) need a manual download (see the notice in the corner).`
					: 'A new instance is being created. Check the Library for progress.',
		})
		if (converted.unresolved > 0) {
			addNotification({
				type: 'warning',
				title: 'Some files were skipped',
				text: `${converted.unresolved} file(s) in this modpack no longer exist on CurseForge.`,
			})
		}
	} catch (error) {
		handleError(error as Error)
	} finally {
		const next = new Set(installing.value)
		next.delete(project.id)
		installing.value = next
	}
}

onMounted(async () => {
	try {
		available.value = await curseforgeAvailable()
		if (!props.instance) {
			instances.value = (await listInstances()) ?? []
		}
	} catch (error) {
		handleError(error as Error)
		available.value = false
	}
	runSearch()
})
</script>

<template>
	<div class="flex flex-col gap-4">
		<div
			v-if="available === false"
			class="rounded-2xl border border-solid border-surface-4 bg-bg-raised p-6 text-secondary"
		>
			<h2 class="m-0 text-lg font-semibold text-contrast">CurseForge isn't set up yet</h2>
			<p class="m-0 mt-2">
				This build of Ouro doesn't have a CurseForge API key yet, so CurseForge search is turned
				off. Modrinth works normally in the meantime.
			</p>
		</div>

		<div
			v-else-if="!cfClass"
			class="rounded-2xl border border-solid border-surface-4 bg-bg-raised p-6 text-secondary"
		>
			This kind of content isn't available on CurseForge.
		</div>

		<template v-else-if="available">
			<div class="flex flex-wrap items-center gap-3">
				<input
					v-model="query"
					type="search"
					class="cf-input min-w-[16rem] flex-1"
					placeholder="Search CurseForge…"
					aria-label="Search CurseForge"
				/>
				<select v-model="sort" class="cf-input" aria-label="Sort by">
					<option v-for="option in sortOptions" :key="option.value" :value="option.value">
						{{ option.label }}
					</option>
				</select>
				<select
					v-if="!instance && !isModpack"
					v-model="chosenInstanceId"
					class="cf-input"
					aria-label="Install to instance"
				>
					<option value="">Choose an instance to install to…</option>
					<option v-for="i in instances" :key="i.id" :value="i.id">
						{{ i.name }} ({{ i.loader }} {{ i.game_version }})
					</option>
				</select>
			</div>

			<p v-if="targetInstance" class="m-0 text-sm text-secondary">
				Showing files for <span class="text-contrast">{{ targetInstance.name }}</span>
				({{ targetInstance.loader }} {{ targetInstance.game_version }})
			</p>

			<div v-if="errorMessage" class="rounded-2xl bg-bg-raised p-4 text-red" role="alert">
				{{ errorMessage }}
			</div>

			<div v-if="loading && !results" class="p-6 text-secondary">Searching CurseForge…</div>

			<div
				v-else-if="results && results.hits.length === 0"
				class="rounded-2xl bg-bg-raised p-6 text-secondary"
			>
				No results. Try a different search.
			</div>

			<div
				v-else-if="results"
				class="grid grid-cols-1 gap-3 transition-opacity xl:grid-cols-2"
				:class="{ 'opacity-60': loading }"
			>
				<article
					v-for="project in results.hits"
					:key="project.id"
					class="cf-card flex gap-4 rounded-2xl border border-solid border-surface-4 bg-bg-raised p-4"
				>
					<img
						v-if="project.icon_url"
						:src="project.icon_url"
						alt=""
						class="size-16 shrink-0 rounded-xl object-cover"
						loading="lazy"
					/>
					<div v-else class="size-16 shrink-0 rounded-xl bg-surface-4" />
					<div class="flex min-w-0 flex-1 flex-col gap-1">
						<div class="flex items-baseline gap-2">
							<button
								class="cf-title truncate text-left text-lg font-semibold text-contrast"
								:title="`Open ${project.name} on CurseForge`"
								@click="openUrl(project.website_url)"
							>
								{{ project.name }}
							</button>
							<span class="truncate text-sm text-secondary"
								>by {{ project.authors.join(', ') || 'unknown' }}</span
							>
						</div>
						<p class="m-0 line-clamp-2 text-secondary">{{ project.summary }}</p>
						<div class="mt-auto flex flex-wrap items-center gap-3 pt-2 text-sm text-secondary">
							<span>{{ formatDownloads(project.downloads) }} downloads</span>
							<span
								v-if="!project.allows_third_party_downloads"
								class="rounded-full bg-surface-4 px-2 py-0.5 text-orange"
								title="The author blocks downloads from third-party launchers"
							>
								Manual download only
							</span>
							<button
								v-if="!isModpack"
								class="cf-install ml-auto"
								:disabled="!targetInstance || installing.has(project.id)"
								:title="targetInstance ? '' : 'Choose an instance first'"
								@click="install(project)"
							>
								{{ installing.has(project.id) ? 'Installing…' : 'Install' }}
							</button>
							<button
								v-else
								class="cf-install ml-auto"
								:disabled="installing.has(project.id)"
								@click="installModpack(project)"
							>
								{{ installing.has(project.id) ? 'Preparing…' : 'Install modpack' }}
							</button>
						</div>
					</div>
				</article>
			</div>

			<div v-if="results && totalPages > 1" class="flex items-center justify-center gap-3">
				<button class="cf-link" :disabled="page === 0 || loading" @click="page--">
					Previous
				</button>
				<span class="text-secondary">Page {{ page + 1 }} of {{ totalPages }}</span>
				<button class="cf-link" :disabled="page + 1 >= totalPages || loading" @click="page++">
					Next
				</button>
			</div>
		</template>
	</div>
</template>

<style scoped>
.cf-input {
	border-radius: 0.75rem;
	border: 1px solid var(--surface-4, #1b1b20);
	background: var(--color-button-bg);
	color: var(--color-contrast);
	padding: 0.55rem 0.8rem;
	font: inherit;
}

.cf-input:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 1px;
}

.cf-card {
	transition:
		transform 0.35s cubic-bezier(0.34, 1.56, 0.64, 1),
		border-color 0.2s ease;
}

.cf-card:hover {
	transform: translateY(-2px);
	border-color: var(--color-brand-highlight);
}

.cf-title {
	background: none;
	border: none;
	padding: 0;
	cursor: pointer;
}

.cf-title:hover {
	color: var(--color-brand);
}

.cf-install {
	border: none;
	border-radius: 999px;
	padding: 0.4rem 1rem;
	font-weight: 700;
	color: var(--color-accent-contrast);
	background: var(--ouro-gradient, var(--color-brand));
	cursor: pointer;
}

.cf-install:disabled {
	opacity: 0.5;
	cursor: not-allowed;
}

.cf-link {
	border: 1px solid var(--surface-4, #1b1b20);
	border-radius: 999px;
	padding: 0.35rem 0.9rem;
	background: var(--color-button-bg);
	color: var(--color-contrast);
	cursor: pointer;
}

.cf-link:disabled {
	opacity: 0.5;
	cursor: not-allowed;
}

@media (prefers-reduced-motion: reduce) {
	.cf-card {
		transition: none;
	}
	.cf-card:hover {
		transform: none;
	}
}
</style>
