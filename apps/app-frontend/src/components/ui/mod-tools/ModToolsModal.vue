<script setup lang="ts">
import { CheckIcon, SpinnerIcon } from '@modrinth/assets'
import { injectNotificationManager } from '@modrinth/ui'
import { ref } from 'vue'

import {
	checkMods,
	installPerformancePack,
	type ModIssue,
	performancePackFor,
	type PerformancePackResult,
} from '@/helpers/mod-tools'

const props = defineProps<{
	instanceId: string
	instanceName: string
	loader: string
	gameVersion: string
}>()
const emit = defineEmits<{ changed: [] }>()

const { handleError } = injectNotificationManager()

type Mode = 'check' | 'perf-confirm' | 'perf-running' | 'perf-done'
const open = ref(false)
const mode = ref<Mode>('check')
const loading = ref(false)
const issues = ref<ModIssue[]>([])
const perfResult = ref<PerformancePackResult | null>(null)

async function showCheck() {
	mode.value = 'check'
	open.value = true
	loading.value = true
	try {
		issues.value = await checkMods(props.instanceId)
	} catch (error) {
		handleError(error as Error)
		open.value = false
	} finally {
		loading.value = false
	}
}

function showPerformancePack() {
	mode.value = 'perf-confirm'
	perfResult.value = null
	open.value = true
}

async function runPerformancePack() {
	mode.value = 'perf-running'
	try {
		perfResult.value = await installPerformancePack(
			props.instanceId,
			props.loader,
			props.gameVersion,
		)
		mode.value = 'perf-done'
		if (perfResult.value.installed.length) emit('changed')
	} catch (error) {
		handleError(error as Error)
		open.value = false
	}
}

function close() {
	if (mode.value === 'perf-running') return
	open.value = false
}

defineExpose({ showCheck, showPerformancePack })
</script>

<template>
	<Teleport to="body">
		<Transition name="tools-modal">
			<div v-if="open" class="tools-backdrop" @click.self="close">
				<div class="tools-modal" role="dialog" aria-modal="true" aria-labelledby="tools-title">
					<!-- Mod checker -->
					<template v-if="mode === 'check'">
						<p class="ouro-eyebrow">Check mods</p>
						<h2 id="tools-title" class="title">{{ instanceName }}</h2>
						<div v-if="loading" class="status">
							<SpinnerIcon class="animate-spin" aria-hidden="true" /> Looking inside your mods…
						</div>
						<div v-else-if="issues.length === 0" class="status ok">
							<CheckIcon aria-hidden="true" /> No problems found. No duplicate mods, and every mod
							is built for {{ loader }}.
						</div>
						<ul v-else class="issue-list">
							<li v-for="issue in issues" :key="issue.title" class="issue">
								<h3 class="m-0 text-base font-semibold text-contrast">{{ issue.title }}</h3>
								<p class="m-0 mt-1 text-secondary">{{ issue.detail }}</p>
								<ul class="file-list">
									<li v-for="file in issue.files" :key="file">{{ file }}</li>
								</ul>
							</li>
						</ul>
						<p v-if="!loading && issues.length" class="m-0 mt-3 text-sm text-secondary">
							Disable or remove the files listed above from the Content page. Take a snapshot first
							if you want an easy way back.
						</p>
					</template>

					<!-- Performance pack -->
					<template v-else>
						<p class="ouro-eyebrow">Performance pack</p>
						<h2 id="tools-title" class="title">Make {{ instanceName }} run faster</h2>
						<template v-if="mode === 'perf-confirm'">
							<p v-if="performancePackFor(loader).length" class="m-0 text-secondary">
								Ouro will add these well-known performance mods from Modrinth (only ones that
								support {{ loader }} {{ gameVersion }}):
							</p>
							<p v-else class="m-0 text-secondary">
								There’s no performance pack for {{ loader }} instances.
							</p>
							<div class="mt-3 flex flex-wrap gap-2">
								<span v-for="mod in performancePackFor(loader)" :key="mod.slug" class="chip">
									{{ mod.name }}
								</span>
							</div>
						</template>
						<div v-else-if="mode === 'perf-running'" class="status">
							<SpinnerIcon class="animate-spin" aria-hidden="true" /> Installing performance mods…
						</div>
						<div v-else-if="perfResult" class="flex flex-col gap-2">
							<p v-if="perfResult.installed.length" class="m-0 text-contrast">
								<strong>Added:</strong> {{ perfResult.installed.join(', ') }}
							</p>
							<p v-if="perfResult.alreadyHad.length" class="m-0 text-secondary">
								Already installed: {{ perfResult.alreadyHad.join(', ') }}
							</p>
							<p v-if="perfResult.unavailable.length" class="m-0 text-secondary">
								Not available for {{ loader }} {{ gameVersion }}:
								{{ perfResult.unavailable.join(', ') }}
							</p>
						</div>
					</template>

					<div class="mt-6 flex justify-end gap-2">
						<button
							v-if="mode === 'perf-confirm' && performancePackFor(loader).length"
							class="tools-btn primary"
							@click="runPerformancePack"
						>
							Add performance mods
						</button>
						<button class="tools-btn" :disabled="mode === 'perf-running'" @click="close">
							{{ mode === 'perf-confirm' ? 'Cancel' : 'Done' }}
						</button>
					</div>
				</div>
			</div>
		</Transition>
	</Teleport>
</template>

<style scoped>
.tools-backdrop {
	position: fixed;
	inset: 0;
	z-index: 110;
	display: grid;
	place-items: center;
	padding: 1rem;
	background: rgba(0, 0, 0, 0.7);
	backdrop-filter: blur(8px);
}

.tools-modal {
	width: min(38rem, 100%);
	max-height: calc(100vh - 2rem);
	overflow: auto;
	padding: 1.5rem;
	border-radius: 24px;
	background: var(--ouro-card-bg, #0e0e12);
	border: 1px solid var(--ouro-card-border, rgba(255, 255, 255, 0.08));
	box-shadow: var(--ouro-card-shadow, none);
}

.title {
	margin: 0.25rem 0 0.9rem;
	font-size: 1.5rem;
	font-weight: 600;
	letter-spacing: -0.02em;
	color: var(--color-contrast);
}

.status {
	display: flex;
	align-items: center;
	gap: 0.6rem;
	padding: 1rem;
	border-radius: 16px;
	background: rgba(255, 255, 255, 0.04);
	color: var(--color-text-default, #c4c4cc);
}

.status.ok :deep(svg) {
	color: var(--color-brand);
}

.status :deep(svg) {
	width: 20px;
	height: 20px;
	flex-shrink: 0;
}

.issue-list {
	display: flex;
	flex-direction: column;
	gap: 0.6rem;
	margin: 0;
	padding: 0;
	list-style: none;
}

.issue {
	padding: 0.9rem 1rem;
	border-radius: 16px;
	background: rgba(255, 255, 255, 0.04);
	border: 1px solid rgba(255, 255, 255, 0.07);
	border-left: 3px solid var(--color-orange, #ffa347);
}

.file-list {
	margin: 0.5rem 0 0;
	padding-left: 1.1rem;
	color: var(--color-text-default, #c4c4cc);
	font-size: 0.85rem;
}

.chip {
	padding: 0.3rem 0.75rem;
	border-radius: 999px;
	font-size: 0.85rem;
	font-weight: 600;
	color: var(--color-contrast);
	background: rgba(255, 255, 255, 0.06);
	border: 1px solid rgba(255, 255, 255, 0.1);
}

.tools-btn {
	padding: 0.55rem 1.1rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.12);
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
	font: inherit;
	font-weight: 600;
	cursor: pointer;
}

.tools-btn.primary {
	background: #f7f7f8;
	border-color: transparent;
	color: #000;
}

.tools-btn:disabled {
	opacity: 0.5;
	cursor: not-allowed;
}

.tools-btn:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.tools-modal-enter-active,
.tools-modal-leave-active {
	transition: opacity 0.2s ease;
}

.tools-modal-enter-from,
.tools-modal-leave-to {
	opacity: 0;
}
</style>
