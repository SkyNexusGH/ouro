<script setup lang="ts">
import { injectNotificationManager } from '@modrinth/ui'
import { nextTick, ref } from 'vue'

import { type GhAsset, type GhRepoReleases, githubGetReleases, githubInstallAsset } from '@/helpers/github'

const props = defineProps<{ instanceId: string; instanceName?: string }>()
const emit = defineEmits<{ installed: [] }>()

const { addNotification } = injectNotificationManager()

const open = ref(false)
const repoInput = ref('')
const loading = ref(false)
const errorMessage = ref<string | null>(null)
const data = ref<GhRepoReleases | null>(null)
const showPrereleases = ref(false)
const installingUrl = ref<string | null>(null)
const inputRef = ref<HTMLInputElement | null>(null)

function show() {
	open.value = true
	errorMessage.value = null
	nextTick(() => inputRef.value?.focus())
}

function hide() {
	open.value = false
}

async function lookup() {
	if (!repoInput.value.trim()) return
	loading.value = true
	errorMessage.value = null
	data.value = null
	try {
		data.value = await githubGetReleases(repoInput.value)
		if (data.value.releases.length === 0) {
			errorMessage.value = 'No releases with .jar or .zip files were found in this repository.'
		}
	} catch (error) {
		errorMessage.value = String((error as Error)?.message ?? error)
	} finally {
		loading.value = false
	}
}

function formatSize(bytes: number): string {
	if (bytes >= 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
	return `${Math.max(1, Math.round(bytes / 1024))} KB`
}

async function install(asset: GhAsset) {
	if (!data.value) return
	installingUrl.value = asset.download_url
	try {
		await githubInstallAsset(props.instanceId, data.value.repo, asset.download_url)
		addNotification({
			type: 'success',
			title: `Installed ${asset.name}`,
			text: props.instanceName ? `Added to ${props.instanceName}.` : undefined,
		})
		emit('installed')
	} catch (error) {
		errorMessage.value = String((error as Error)?.message ?? error)
	} finally {
		installingUrl.value = null
	}
}

defineExpose({ show, hide })
</script>

<template>
	<Teleport to="body">
		<Transition name="gh-modal">
			<div v-if="open" class="gh-backdrop" @click.self="hide" @keydown.esc="hide">
				<div class="gh-modal" role="dialog" aria-modal="true" aria-labelledby="gh-modal-title">
					<div class="flex items-center justify-between gap-4">
						<h2 id="gh-modal-title" class="m-0 text-xl font-bold text-contrast">
							Install from GitHub
						</h2>
						<button class="gh-btn" aria-label="Close" @click="hide">Close</button>
					</div>
					<p class="m-0 mt-2 text-secondary">
						For mods that are only published on GitHub. Make sure you trust the repository: files
						from GitHub aren't reviewed by Modrinth or CurseForge.
					</p>
					<form class="mt-4 flex gap-2" @submit.prevent="lookup">
						<input
							ref="inputRef"
							v-model="repoInput"
							class="gh-input flex-1"
							placeholder="owner/repo or https://github.com/owner/repo"
							aria-label="GitHub repository"
						/>
						<button class="gh-primary" type="submit" :disabled="loading || !repoInput.trim()">
							{{ loading ? 'Loading…' : 'Find releases' }}
						</button>
					</form>

					<p v-if="errorMessage" class="m-0 mt-3 text-red" role="alert">{{ errorMessage }}</p>

					<div v-if="data && data.releases.length > 0" class="mt-4">
						<label class="flex items-center gap-2 text-sm text-secondary">
							<input v-model="showPrereleases" type="checkbox" />
							Show pre-releases
						</label>
						<div class="mt-3 flex max-h-[50vh] flex-col gap-3 overflow-y-auto pr-1">
							<section
								v-for="release in data.releases.filter((r) => showPrereleases || !r.prerelease)"
								:key="release.tag"
								class="rounded-xl border border-solid border-surface-4 p-3"
							>
								<div class="flex items-baseline justify-between gap-3">
									<h3 class="m-0 text-base font-semibold text-contrast">
										{{ release.name }}
										<span v-if="release.prerelease" class="text-sm text-orange">pre-release</span>
									</h3>
									<span class="shrink-0 text-sm text-secondary">{{
										release.published_at ? new Date(release.published_at).toLocaleDateString() : ''
									}}</span>
								</div>
								<ul class="m-0 mt-2 flex list-none flex-col gap-2 p-0">
									<li
										v-for="asset in release.assets"
										:key="asset.download_url"
										class="flex items-center justify-between gap-3"
									>
										<span class="min-w-0 truncate text-contrast" :title="asset.name">
											{{ asset.name }}
											<span class="text-sm text-secondary">· {{ formatSize(asset.size) }}</span>
										</span>
										<button
											class="gh-primary shrink-0"
											:disabled="installingUrl !== null"
											@click="install(asset)"
										>
											{{ installingUrl === asset.download_url ? 'Installing…' : 'Install' }}
										</button>
									</li>
								</ul>
							</section>
						</div>
					</div>
				</div>
			</div>
		</Transition>
	</Teleport>
</template>

<style scoped>
.gh-backdrop {
	position: fixed;
	inset: 0;
	z-index: 100;
	display: grid;
	place-items: center;
	padding: 1rem;
	background: rgba(0, 0, 0, 0.7);
}

.gh-modal {
	width: min(40rem, 100%);
	max-height: calc(100vh - 2rem);
	overflow: auto;
	padding: 1.25rem;
	border-radius: 1.25rem;
	border: 1px solid var(--brand-gradient-border, #1b1b20);
	background: var(--color-raised-bg);
}

.gh-input {
	border-radius: 0.75rem;
	border: 1px solid var(--surface-4, #1b1b20);
	background: var(--color-button-bg);
	color: var(--color-contrast);
	padding: 0.55rem 0.8rem;
	font: inherit;
}

.gh-input:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 1px;
}

.gh-primary {
	border: none;
	border-radius: 999px;
	padding: 0.45rem 1rem;
	font-weight: 700;
	color: var(--color-accent-contrast);
	background: var(--ouro-gradient, var(--color-brand));
	cursor: pointer;
}

.gh-primary:disabled {
	opacity: 0.5;
	cursor: not-allowed;
}

.gh-btn {
	border: 1px solid var(--surface-4, #1b1b20);
	border-radius: 999px;
	padding: 0.35rem 0.9rem;
	background: var(--color-button-bg);
	color: var(--color-contrast);
	cursor: pointer;
}

.gh-modal-enter-active {
	transition: opacity 0.2s ease;
}
.gh-modal-enter-active .gh-modal {
	transition: transform 0.45s cubic-bezier(0.34, 1.56, 0.64, 1);
}
.gh-modal-leave-active {
	transition: opacity 0.15s ease;
}
.gh-modal-enter-from,
.gh-modal-leave-to {
	opacity: 0;
}
.gh-modal-enter-from .gh-modal {
	transform: scale(0.92) translateY(12px);
}

@media (prefers-reduced-motion: reduce) {
	.gh-modal-enter-active .gh-modal {
		transition: none;
	}
	.gh-modal-enter-from .gh-modal {
		transform: none;
	}
}
</style>
