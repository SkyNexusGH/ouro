<script setup lang="ts">
import { HistoryIcon, SaveIcon, SpinnerIcon, TrashIcon, UndoIcon } from '@modrinth/assets'
import { injectNotificationManager } from '@modrinth/ui'
import dayjs from 'dayjs'
import relativeTime from 'dayjs/plugin/relativeTime'
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'

import {
	createSnapshot,
	deleteSnapshot,
	listSnapshots,
	restoreSnapshot,
	type SnapshotInfo,
} from '@/helpers/snapshots'

dayjs.extend(relativeTime)

const route = useRoute()
const instanceId = computed(() => String(route.params.id))
const { addNotification, handleError } = injectNotificationManager()

const snapshots = ref<SnapshotInfo[] | null>(null)
const label = ref('')
const creating = ref(false)
const busyId = ref<string | null>(null)
// Two-step confirm: first click arms the button, second click within 4s acts.
const armed = ref<{ id: string; action: 'restore' | 'delete' } | null>(null)
let armTimer: ReturnType<typeof setTimeout> | undefined

function formatSize(bytes: number) {
	if (bytes >= 1024 ** 3) return `${(bytes / 1024 ** 3).toFixed(1)} GB`
	if (bytes >= 1024 ** 2) return `${(bytes / 1024 ** 2).toFixed(1)} MB`
	return `${Math.max(1, Math.round(bytes / 1024))} KB`
}

async function refresh() {
	try {
		snapshots.value = await listSnapshots(instanceId.value)
	} catch (error) {
		handleError(error as Error)
		snapshots.value = []
	}
}

async function take() {
	creating.value = true
	try {
		await createSnapshot(instanceId.value, label.value || undefined)
		label.value = ''
		addNotification({ type: 'success', title: 'Snapshot saved' })
		await refresh()
	} catch (error) {
		handleError(error as Error)
	} finally {
		creating.value = false
	}
}

function arm(id: string, action: 'restore' | 'delete') {
	armed.value = { id, action }
	clearTimeout(armTimer)
	armTimer = setTimeout(() => (armed.value = null), 4000)
}

function isArmed(id: string, action: 'restore' | 'delete') {
	return armed.value?.id === id && armed.value.action === action
}

async function onRestore(snapshot: SnapshotInfo) {
	if (!isArmed(snapshot.id, 'restore')) return arm(snapshot.id, 'restore')
	armed.value = null
	busyId.value = snapshot.id
	try {
		await restoreSnapshot(instanceId.value, snapshot.id)
		addNotification({
			type: 'success',
			title: 'Instance restored',
			text: `Rolled back to “${snapshot.label}”. A “Before restore” snapshot was saved in case you want to undo.`,
		})
		await refresh()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busyId.value = null
	}
}

async function onDelete(snapshot: SnapshotInfo) {
	if (!isArmed(snapshot.id, 'delete')) return arm(snapshot.id, 'delete')
	armed.value = null
	busyId.value = snapshot.id
	try {
		await deleteSnapshot(instanceId.value, snapshot.id)
		await refresh()
	} catch (error) {
		handleError(error as Error)
	} finally {
		busyId.value = null
	}
}

onMounted(refresh)
</script>

<template>
	<div class="flex flex-col gap-5">
		<section class="snap-card flex flex-col gap-3 p-5">
			<div class="flex flex-col gap-1">
				<p class="ouro-eyebrow">Snapshots</p>
				<h2 class="m-0 text-xl font-semibold tracking-tight text-contrast">
					Save this instance’s current state
				</h2>
				<p class="m-0 text-secondary">
					A snapshot saves your mods, configs, resource packs, and shader packs. If an update
					breaks something, restore it in one click. Worlds aren’t included.
				</p>
			</div>
			<form class="flex flex-wrap gap-2" @submit.prevent="take">
				<input
					v-model="label"
					class="snap-input min-w-[14rem] flex-1"
					maxlength="60"
					placeholder="Name (optional), e.g. “Before 1.21 update”"
					aria-label="Snapshot name"
				/>
				<button type="submit" class="snap-btn primary" :disabled="creating">
					<SpinnerIcon v-if="creating" class="animate-spin" aria-hidden="true" />
					<SaveIcon v-else aria-hidden="true" />
					{{ creating ? 'Saving…' : 'Take snapshot' }}
				</button>
			</form>
		</section>

		<div v-if="snapshots === null" class="text-secondary">Loading snapshots…</div>
		<div v-else-if="snapshots.length === 0" class="snap-card p-6 text-center text-secondary">
			<HistoryIcon class="mx-auto mb-2 size-8 opacity-60" aria-hidden="true" />
			No snapshots yet. Ouro also takes one automatically before restores and bulk updates.
		</div>
		<ul v-else class="m-0 flex list-none flex-col gap-2.5 p-0">
			<li v-for="snapshot in snapshots" :key="snapshot.id" class="snap-card snap-row">
				<div class="flex min-w-0 flex-1 flex-col gap-0.5">
					<span class="flex items-center gap-2 truncate font-semibold text-contrast">
						{{ snapshot.label }}
						<span v-if="snapshot.automatic" class="snap-tag">auto</span>
					</span>
					<span class="text-sm text-secondary">
						<time :datetime="snapshot.created" :title="dayjs(snapshot.created).format('MMMM D, YYYY h:mm A')">
							{{ dayjs(snapshot.created).fromNow() }}
						</time>
						· {{ snapshot.file_count }} files · {{ formatSize(snapshot.size_bytes) }}
					</span>
				</div>
				<button
					class="snap-btn"
					:class="{ danger: isArmed(snapshot.id, 'restore') }"
					:disabled="busyId !== null"
					@click="onRestore(snapshot)"
				>
					<SpinnerIcon v-if="busyId === snapshot.id" class="animate-spin" aria-hidden="true" />
					<UndoIcon v-else aria-hidden="true" />
					{{ isArmed(snapshot.id, 'restore') ? 'Click again to restore' : 'Restore' }}
				</button>
				<button
					class="snap-btn icon"
					:class="{ danger: isArmed(snapshot.id, 'delete') }"
					:aria-label="isArmed(snapshot.id, 'delete') ? 'Click again to delete' : 'Delete snapshot'"
					:title="isArmed(snapshot.id, 'delete') ? 'Click again to delete' : 'Delete'"
					:disabled="busyId !== null"
					@click="onDelete(snapshot)"
				>
					<TrashIcon aria-hidden="true" />
				</button>
			</li>
		</ul>
	</div>
</template>

<style scoped>
.snap-card {
	border-radius: 20px;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
	box-shadow: var(--ouro-card-shadow);
}

.snap-row {
	display: flex;
	align-items: center;
	gap: 0.75rem;
	padding: 0.85rem 1rem;
}

.snap-input {
	padding: 0.55rem 0.9rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.1);
	background: rgba(255, 255, 255, 0.04);
	color: var(--color-contrast);
	font: inherit;
}

.snap-input:focus-visible,
.snap-btn:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.snap-btn {
	display: inline-flex;
	align-items: center;
	gap: 0.45rem;
	padding: 0.5rem 1rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.12);
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
	font: inherit;
	font-weight: 600;
	white-space: nowrap;
	cursor: pointer;
	transition:
		transform 0.3s cubic-bezier(0.22, 1, 0.36, 1),
		background 0.2s;
}

.snap-btn.icon {
	padding: 0.5rem;
}

.snap-btn :deep(svg) {
	width: 18px;
	height: 18px;
}

.snap-btn.primary {
	background: #f7f7f8;
	color: #000;
	border-color: transparent;
}

.snap-btn.danger {
	background: var(--color-red, #ff496e);
	color: #000;
	border-color: transparent;
}

.snap-btn:hover:not(:disabled) {
	transform: translateY(-1px);
}

.snap-btn:disabled {
	opacity: 0.5;
	cursor: not-allowed;
}

.snap-tag {
	padding: 0.05rem 0.5rem;
	border-radius: 999px;
	font-size: 0.7rem;
	font-weight: 600;
	letter-spacing: 0.08em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f);
	background: rgba(255, 255, 255, 0.06);
}
</style>
