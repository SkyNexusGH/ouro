<script setup lang="ts">
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import { ref } from 'vue'
import { useRouter } from 'vue-router'

import { useAppEvent } from '@/composables/use-app-event'
import { get as getInstance } from '@/helpers/instance'
import { analyzeRecentCrash, type CrashAnalysis } from '@/helpers/mod-tools'

const router = useRouter()

const open = ref(false)
const analysis = ref<CrashAnalysis | null>(null)
const instanceId = ref('')
const instanceName = ref('')
const showDetails = ref(false)

// When Minecraft exits, check whether it crashed and explain why.
useAppEvent('process', async (event: { instance_id: string; event: string }) => {
	if (event.event !== 'finished') return
	try {
		const result = await analyzeRecentCrash(event.instance_id, 3)
		if (!result) return
		const instance = await getInstance(event.instance_id).catch(() => null)
		instanceId.value = event.instance_id
		instanceName.value = instance?.name ?? 'Minecraft'
		analysis.value = result
		showDetails.value = false
		open.value = true
	} catch {
		// Analysis is best-effort; never get in the way of the user.
	}
})

function close() {
	open.value = false
}

async function openReport() {
	if (analysis.value) await revealItemInDir(analysis.value.source_file).catch(() => {})
}

async function goToSnapshots() {
	close()
	await router.push(`/instance/${encodeURIComponent(instanceId.value)}/snapshots`)
}

async function goToContent() {
	close()
	await router.push(`/instance/${encodeURIComponent(instanceId.value)}`)
}
</script>

<template>
	<Teleport to="body">
		<Transition name="crash-modal">
			<div v-if="open && analysis" class="crash-backdrop" @click.self="close">
				<div class="crash-modal" role="dialog" aria-modal="true" aria-labelledby="crash-title">
					<p class="ouro-eyebrow">Crash helper</p>
					<h2 id="crash-title" class="m-0 mt-1 text-2xl font-semibold tracking-tight text-contrast">
						{{ instanceName }} crashed
					</h2>
					<p class="m-0 mt-1 text-secondary">Here’s what Ouro found in the crash report.</p>

					<div class="mt-4 flex flex-col gap-3">
						<section v-for="cause in analysis.causes" :key="cause.title" class="cause">
							<h3 class="m-0 text-base font-semibold text-contrast">{{ cause.title }}</h3>
							<p class="m-0 mt-1 text-secondary">{{ cause.detail }}</p>
							<p class="m-0 mt-2 text-contrast"><strong>Try this:</strong> {{ cause.fix }}</p>
						</section>
					</div>

					<div v-if="analysis.mods.length" class="mt-4">
						<p class="ouro-eyebrow">Mods involved</p>
						<div class="mt-2 flex flex-wrap gap-2">
							<span v-for="mod in analysis.mods" :key="mod" class="mod-chip">{{ mod }}</span>
						</div>
					</div>

					<div v-if="analysis.excerpt.length" class="mt-4">
						<button class="link-btn" :aria-expanded="showDetails" @click="showDetails = !showDetails">
							{{ showDetails ? 'Hide' : 'Show' }} technical details
						</button>
						<pre v-if="showDetails" class="excerpt">{{ analysis.excerpt.join('\n') }}</pre>
					</div>

					<div class="mt-6 flex flex-wrap justify-end gap-2">
						<button class="crash-btn" @click="openReport">Show crash report</button>
						<button class="crash-btn" @click="goToContent">View mods</button>
						<button class="crash-btn primary" @click="goToSnapshots">Roll back with a snapshot</button>
					</div>
					<button class="close-x" aria-label="Close" @click="close">✕</button>
				</div>
			</div>
		</Transition>
	</Teleport>
</template>

<style scoped>
.crash-backdrop {
	position: fixed;
	inset: 0;
	z-index: 120;
	display: grid;
	place-items: center;
	padding: 1rem;
	background: rgba(0, 0, 0, 0.7);
	backdrop-filter: blur(8px);
}

.crash-modal {
	position: relative;
	width: min(40rem, 100%);
	max-height: calc(100vh - 2rem);
	overflow: auto;
	padding: 1.5rem;
	border-radius: 24px;
	background: var(--ouro-card-bg, #0e0e12);
	border: 1px solid var(--ouro-card-border, rgba(255, 255, 255, 0.08));
	box-shadow: var(--ouro-card-shadow, none);
}

.cause {
	padding: 0.9rem 1rem;
	border-radius: 16px;
	background: rgba(255, 255, 255, 0.04);
	border: 1px solid rgba(255, 255, 255, 0.07);
	border-left: 3px solid var(--color-red, #ff496e);
}

.mod-chip {
	padding: 0.25rem 0.7rem;
	border-radius: 999px;
	font-size: 0.85rem;
	font-weight: 600;
	color: var(--color-contrast);
	background: rgba(255, 255, 255, 0.06);
	border: 1px solid rgba(255, 255, 255, 0.1);
}

.excerpt {
	margin: 0.5rem 0 0;
	padding: 0.75rem;
	max-height: 14rem;
	overflow: auto;
	border-radius: 12px;
	background: #000;
	color: var(--color-text-default, #c4c4cc);
	font-size: 0.78rem;
	white-space: pre-wrap;
	word-break: break-word;
}

.link-btn {
	padding: 0;
	border: none;
	background: none;
	color: var(--color-text-tertiary, #85858f);
	font: inherit;
	font-size: 0.9rem;
	text-decoration: underline;
	cursor: pointer;
}

.crash-btn {
	padding: 0.55rem 1.1rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.12);
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
	font: inherit;
	font-weight: 600;
	cursor: pointer;
}

.crash-btn.primary {
	background: #f7f7f8;
	border-color: transparent;
	color: #000;
}

.crash-btn:focus-visible,
.link-btn:focus-visible,
.close-x:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.close-x {
	position: absolute;
	top: 1rem;
	right: 1rem;
	width: 2rem;
	height: 2rem;
	border-radius: 999px;
	border: none;
	background: rgba(255, 255, 255, 0.06);
	color: var(--color-contrast);
	cursor: pointer;
}

.crash-modal-enter-active,
.crash-modal-leave-active {
	transition: opacity 0.2s ease;
}

.crash-modal-enter-from,
.crash-modal-leave-to {
	opacity: 0;
}
</style>
