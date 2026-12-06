<template>
	<div class="flex min-w-0 gap-2 items-center">
		<DownloadManager />
		<div v-if="downloadState.total > 0 || hasActiveLoadingBars" class="relative">
			<IconButton
				v-tooltip="downloadToggleLabel"
				:color="downloadState.hidden > 0 ? 'brand' : undefined"
				type="quiet"
				:label="downloadToggleLabel"
				@click="toggleDownloadNotifications"
			>
				<DownloadIcon />
			</IconButton>
		</div>
		<div v-if="offline" class="flex items-center gap-1">
			<UnplugIcon class="text-secondary" />
			<span class="text-sm text-contrast"> {{ formatMessage(messages.offline) }} </span>
		</div>
		<AppUpdateButton />
		<div v-if="selectedProcess" class="run-pill playing">
			<span class="pulse" aria-hidden="true" />
			<img v-if="selectedIcon" :src="selectedIcon" alt="" class="run-icon" />
			<router-link
				v-tooltip="formatMessage(messages.viewInstance)"
				:to="`/instance/${encodeURIComponent(selectedProcess.instance.id)}`"
				class="run-name"
			>
				{{ selectedProcess.instance.name }}
			</router-link>
			<FloatingMenu
				v-if="currentProcesses.length > 1"
				placement="bottom"
				@open="showInstances = true"
				@close="showInstances = false"
			>
				<button
					v-tooltip="
						showInstances
							? formatMessage(messages.hideMoreRunningInstances)
							: formatMessage(messages.showMoreRunningInstances)
					"
					class="run-more"
					:aria-label="
						showInstances
							? formatMessage(messages.hideMoreRunningInstances)
							: formatMessage(messages.showMoreRunningInstances)
					"
				>
					+{{ currentProcesses.length - 1 }}
				</button>
				<template #popper>
					<div class="flex w-[20rem] max-h-[24rem] flex-col gap-1 overflow-auto">
						<div
							v-for="process in currentProcesses"
							:key="process.uuid"
							class="run-row"
							:class="{ primary: process.uuid === selectedProcess.uuid }"
						>
							<button
								v-tooltip.left="
									process.uuid === selectedProcess.uuid
										? formatMessage(messages.primaryInstance)
										: formatMessage(messages.makePrimaryInstance)
								"
								class="flex min-w-0 flex-grow items-center gap-2"
								:disabled="process.uuid === selectedProcess.uuid"
								@click="selectProcess(process)"
							>
								<span class="pulse" aria-hidden="true" />
								<span class="mr-auto truncate text-contrast">{{ process.instance.name }}</span>
							</button>
							<button
								v-tooltip="formatMessage(messages.viewLogs)"
								class="run-btn"
								:aria-label="formatMessage(messages.viewLogs)"
								@click.stop="goToTerminal(process.instance.id)"
							>
								<TerminalSquareIcon />
							</button>
							<button
								v-tooltip="formatMessage(messages.stopInstance)"
								class="run-btn stop"
								:aria-label="formatMessage(messages.stopInstance)"
								@click.stop="stop(process)"
							>
								<StopCircleIcon />
							</button>
						</div>
					</div>
				</template>
			</FloatingMenu>
			<span class="run-sep" aria-hidden="true" />
			<button
				v-tooltip="formatMessage(messages.viewLogs)"
				class="run-btn"
				:aria-label="formatMessage(messages.viewLogs)"
				@click="goToTerminal()"
			>
				<TerminalSquareIcon />
			</button>
			<button
				v-tooltip="formatMessage(messages.stopInstance)"
				class="run-btn stop"
				:aria-label="formatMessage(messages.stopInstance)"
				@click="stop(selectedProcess)"
			>
				<StopCircleIcon />
			</button>
		</div>
		<div v-else v-tooltip="formatMessage(messages.noInstancesRunning)" class="run-pill idle">
			<span class="idle-dot" aria-hidden="true" />
			Ready to play
		</div>
	</div>
</template>

<script setup lang="ts">
import { DownloadIcon, StopCircleIcon, TerminalSquareIcon, UnplugIcon } from '@modrinth/assets'
import {
	defineMessages,
	FloatingMenu,
	IconButton,
	injectNotificationManager,
	injectPopupNotificationManager,
	type PopupNotificationProgressItem,
	type PopupNotificationStandard,
	useVIntl,
} from '@modrinth/ui'
import { convertFileSrc } from '@tauri-apps/api/core'
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'

import AppUpdateButton from '@/components/ui/app-update-button/index.vue'
import DownloadManager from '@/components/ui/download-manager/index.vue'
import { useAppEvent } from '@/composables/use-app-event'
import { get_many as getInstances, getInstanceIconUrl } from '@/helpers/instance'
import { get_all as getRunningProcesses, kill as killProcess } from '@/helpers/process'
import type { LoadingBar } from '@/helpers/state'
import { progress_bars_list } from '@/helpers/state'
import type { GameInstance } from '@/helpers/types'

const { handleError } = injectNotificationManager()
const popupNotificationManager = injectPopupNotificationManager()
const { formatMessage } = useVIntl()

const router = useRouter()

const showInstances = ref(false)

interface RunningProcess {
	uuid: string
	instance_id: string
	instance: GameInstance
}

const messages = defineMessages({
	offline: {
		id: 'app.action-bar.offline',
		defaultMessage: 'Offline',
	},
	viewInstance: {
		id: 'app.action-bar.view-instance',
		defaultMessage: 'View instance',
	},
	showMoreRunningInstances: {
		id: 'app.action-bar.show-more-running-instances',
		defaultMessage: 'Show more running instances',
	},
	hideMoreRunningInstances: {
		id: 'app.action-bar.hide-more-running-instances',
		defaultMessage: 'Hide more running instances',
	},
	primaryInstance: {
		id: 'app.action-bar.primary-instance',
		defaultMessage: 'Primary instance',
	},
	makePrimaryInstance: {
		id: 'app.action-bar.make-primary-instance',
		defaultMessage: 'Make primary instance',
	},
	stopInstance: {
		id: 'app.action-bar.stop-instance',
		defaultMessage: 'Stop instance',
	},
	viewLogs: {
		id: 'app.action-bar.view-logs',
		defaultMessage: 'View logs',
	},
	noInstancesRunning: {
		id: 'app.action-bar.no-instances-running',
		defaultMessage: 'No instances running',
	},
	downloadingJava: {
		id: 'app.action-bar.downloading-java',
		defaultMessage: 'Downloading Java {version}',
	},
	downloads: {
		id: 'app.action-bar.downloads',
		defaultMessage: 'Downloads',
	},
	viewActiveDownloads: {
		id: 'app.action-bar.view-active-downloads',
		defaultMessage: 'View active downloads',
	},
	hideDownloads: {
		id: 'app.action-bar.hide-downloads',
		defaultMessage: 'Hide active downloads',
	},
	showDownloads: {
		id: 'app.action-bar.show-downloads',
		defaultMessage: 'Show active downloads',
	},
})

const downloadState = computed(() => popupNotificationManager.getDownloadState())
const downloadToggleLabel = computed(() =>
	formatMessage(
		downloadState.value.hidden > 0
			? messages.showDownloads
			: downloadState.value.total > 0
				? messages.hideDownloads
				: messages.viewActiveDownloads,
	),
)

function toggleDownloadNotifications(): void {
	if (downloadState.value.total > 0) {
		popupNotificationManager.toggleDownloadNotifications()
	} else if (hasActiveLoadingBars.value) {
		openDownloadToast()
	}
}

const currentProcesses = ref<RunningProcess[]>([])
const selectedProcess = ref<RunningProcess | undefined>()
const selectedIcon = computed(() =>
	selectedProcess.value ? getInstanceIconUrl(selectedProcess.value.instance.icon_path) : null,
)

const refresh = async () => {
	const processes = ((await getRunningProcesses().catch((error) => {
		handleError(error)
		return []
	})) ?? []) as Array<{ uuid: string; instance_id: string }>
	const instanceIds = processes.map((process) => process.instance_id)
	const instances: GameInstance[] = await getInstances(instanceIds).catch((error) => {
		handleError(error)
		return []
	})

	currentProcesses.value = processes
		.map((process) => {
			const instance = instances.find((item) => process.instance_id === item.id)
			if (!instance) {
				return null
			}
			return {
				...process,
				instance,
			}
		})
		.filter((process): process is RunningProcess => process !== null)
	if (!selectedProcess.value || !currentProcesses.value.includes(selectedProcess.value)) {
		selectedProcess.value = currentProcesses.value[0]
	}
}

await refresh()

const offline = ref(!navigator.onLine)
function handleOffline() {
	offline.value = true
}
function handleOnline() {
	offline.value = false
}

onMounted(() => {
	window.addEventListener('offline', handleOffline)
	window.addEventListener('online', handleOnline)
})

useAppEvent('process', async () => {
	await refresh()
})

const stop = async (process: RunningProcess) => {
	try {
		await killProcess(process.uuid).catch(handleError)
	} catch (e) {
		console.error(e)
	}
	await refresh()
}

function goToTerminal(instanceId?: string) {
	const selectedInstanceId = instanceId ?? selectedProcess.value?.instance.id
	if (!selectedInstanceId) {
		return
	}
	router.push(`/instance/${encodeURIComponent(selectedInstanceId)}/logs`)
}

const currentLoadingBars = ref<LoadingBar[]>([])
const currentLoadingBarIconUrls = ref<Record<string, string | null>>({})
const notificationId = ref<string | number | null>(null)
const dismissed = ref(false)

function getLoadingBarKey(loadingBar: LoadingBar): string {
	return `${loadingBar.loading_bar_uuid ?? loadingBar.id}`
}

function getLoadingProgress(loadingBar: LoadingBar): number {
	if (!loadingBar.total || loadingBar.total <= 0) {
		return 0
	}
	return Math.max(0, Math.min(1, (loadingBar.current ?? 0) / (loadingBar.total ?? 0)))
}

function getLoadingText(loadingBar: LoadingBar): string {
	return loadingBar.message ?? ''
}

function getDisplayIconUrl(icon: string | null | undefined): string | null {
	if (!icon) {
		return null
	}
	if (/^(https?:|data:|blob:|asset:|tauri:)/.test(icon)) {
		return icon
	}
	return convertFileSrc(icon)
}

function getNotification(): PopupNotificationStandard | null {
	if (!notificationId.value) {
		return null
	}
	const notification = popupNotificationManager
		.getNotifications()
		.find((notification) => notification.id === notificationId.value)
	return notification?.contentType === 'standard' && notification.type === 'download'
		? notification
		: null
}

function removeNotification(): void {
	if (!notificationId.value) {
		return
	}
	popupNotificationManager.removeNotification(notificationId.value)
	notificationId.value = null
}

function buildDownloadItems(): PopupNotificationProgressItem[] {
	return currentLoadingBars.value.map((bar) => ({
		id: getLoadingBarKey(bar),
		title: bar.title ?? '',
		text: getLoadingText(bar),
		iconUrl: currentLoadingBarIconUrls.value[getLoadingBarKey(bar)] ?? null,
		progress: getLoadingProgress(bar),
		waiting: !bar.total || bar.total <= 0,
		progressType: bar.bar_type?.type === 'pack_import' ? 'bytes' : 'percentage',
		progressCurrent: bar.current,
		progressTotal: bar.total,
	}))
}

const hasActiveLoadingBars = computed(() => currentLoadingBars.value.length > 0)

function updateNotification(resummon = false): void {
	if (resummon) {
		dismissed.value = false
	}

	if (currentLoadingBars.value.length === 0) {
		removeNotification()
		dismissed.value = false
		return
	}

	if (notificationId.value && !getNotification()) {
		notificationId.value = null
		dismissed.value = true
	}

	if (dismissed.value && !resummon) {
		return
	}

	const notif = getNotification()
	const progressItems = buildDownloadItems()

	if (notif) {
		notif.title = formatMessage(messages.downloads)
		notif.text = undefined
		notif.progressItems = progressItems
		notif.progress = undefined
		notif.waiting = undefined
	} else {
		const notification = popupNotificationManager.addPopupNotification({
			contentType: 'standard',
			title: formatMessage(messages.downloads),
			type: 'download',
			autoCloseMs: null,
			progressItems,
		})
		notificationId.value = notification.id
	}
}

function formatLoadingBars(loadingBar: LoadingBar): LoadingBar {
	const formatted = { ...loadingBar }
	if (formatted.bar_type?.type === 'java_download') {
		formatted.title = formatMessage(messages.downloadingJava, {
			version: formatted.bar_type.version,
		})
	}
	if (formatted.bar_type?.instance_id) {
		formatted.title = formatted.bar_type.instance_name ?? formatted.bar_type.instance_id
	}
	if (formatted.bar_type?.pack_name) {
		formatted.title = formatted.bar_type.pack_name
	}
	return formatted
}

async function refreshLoadingBars() {
	const bars: Record<string, LoadingBar> = await progress_bars_list().catch((error) => {
		handleError(error)
		return {}
	})

	currentLoadingBars.value = Object.values(bars)
		.map(formatLoadingBars)
		.filter(
			(bar) =>
				bar?.bar_type?.type !== 'launcher_update' &&
				![
					'java_download',
					'pack_file_download',
					'pack_download',
					'minecraft_download',
					'copy_instance',
				].includes(bar?.bar_type?.type ?? ''),
		)

	const instanceIds = Array.from(
		new Set(
			currentLoadingBars.value
				.map((bar) => bar.bar_type?.instance_id)
				.filter((instanceId): instanceId is string => !!instanceId),
		),
	)
	const instances = instanceIds.length
		? await getInstances(instanceIds).catch((error) => {
				handleError(error)
				return []
			})
		: []
	const instanceIconUrls = new Map(
		instances.map((instance) => [instance.id, getDisplayIconUrl(instance.icon_path)]),
	)
	currentLoadingBarIconUrls.value = Object.fromEntries(
		currentLoadingBars.value.map((bar) => {
			const barIconUrl = getDisplayIconUrl(bar.bar_type?.icon)
			const instanceIconUrl = bar.bar_type?.instance_id
				? instanceIconUrls.get(bar.bar_type.instance_id)
				: null
			return [getLoadingBarKey(bar), barIconUrl ?? instanceIconUrl ?? null]
		}),
	)

	currentLoadingBars.value.sort((a, b) => {
		const aKey = `${a.loading_bar_uuid ?? a.id ?? ''}`
		const bKey = `${b.loading_bar_uuid ?? b.id ?? ''}`
		return aKey.localeCompare(bKey)
	})

	updateNotification()
}

await refreshLoadingBars()

useAppEvent('loading', async () => {
	await refreshLoadingBars()
})

function openDownloadToast() {
	updateNotification(true)
}

function selectProcess(process: RunningProcess) {
	selectedProcess.value = process
}

onBeforeUnmount(() => {
	removeNotification()
	dismissed.value = false
	window.removeEventListener('offline', handleOffline)
	window.removeEventListener('online', handleOnline)
})
</script>

<style scoped>
.run-pill {
	--ease: cubic-bezier(0.22, 1, 0.36, 1);
	display: inline-flex;
	align-items: center;
	gap: 0.5rem;
	height: 2.25rem;
	min-width: 0;
	max-width: 15rem;
	padding: 0 0.35rem 0 0.8rem;
	border-radius: 999px;
	font-size: 0.82rem;
	font-weight: 700;
	white-space: nowrap;
	transition:
		background 0.3s var(--ease),
		border-color 0.3s var(--ease);
}

.run-pill.idle {
	padding: 0 0.9rem;
	color: var(--color-text-tertiary, #85858f);
	background: rgba(20, 20, 22, 0.6);
	border: 1px solid rgba(255, 255, 255, 0.08);
}

.idle-dot {
	width: 0.55rem;
	height: 0.55rem;
	border-radius: 999px;
	border: 2px solid currentColor;
	opacity: 0.8;
}

.run-pill.playing {
	color: var(--color-contrast);
	background: rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.1);
	border: 1px solid rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.35);
	box-shadow: 0 0 18px -6px rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.6);
}

.pulse {
	position: relative;
	flex: none;
	width: 0.5rem;
	height: 0.5rem;
	border-radius: 999px;
	background: var(--color-brand);
}

.pulse::after {
	content: '';
	position: absolute;
	inset: 0;
	border-radius: inherit;
	background: var(--color-brand);
	animation: run-pulse 1.8s var(--ease) infinite;
}

@keyframes run-pulse {
	from {
		opacity: 0.7;
		transform: scale(1);
	}
	to {
		opacity: 0;
		transform: scale(2.6);
	}
}

.run-icon {
	flex: none;
	width: 1.35rem;
	height: 1.35rem;
	border-radius: 0.4rem;
	object-fit: cover;
	image-rendering: pixelated;
}

.run-name {
	min-width: 0;
	overflow: hidden;
	text-overflow: ellipsis;
	white-space: nowrap;
	color: var(--color-contrast);
}

.run-name:hover {
	text-decoration: underline;
}

.run-more {
	flex: none;
	height: 1.4rem;
	padding: 0 0.45rem;
	border: none;
	border-radius: 999px;
	font-size: 0.72rem;
	font-weight: 800;
	color: #000;
	background: var(--color-brand);
	cursor: pointer;
}

.run-sep {
	width: 1px;
	height: 1.1rem;
	background: rgba(255, 255, 255, 0.12);
}

.run-btn {
	display: grid;
	place-items: center;
	flex: none;
	width: 1.7rem;
	height: 1.7rem;
	border: none;
	border-radius: 999px;
	color: var(--color-secondary);
	background: transparent;
	cursor: pointer;
	transition:
		background 0.2s var(--ease),
		color 0.2s var(--ease);
}

.run-btn svg {
	width: 1rem;
	height: 1rem;
}

.run-btn:hover {
	background: rgba(255, 255, 255, 0.1);
	color: var(--color-contrast);
}

.run-btn.stop:hover {
	background: var(--color-red, #ff496e);
	color: #fff;
}

.run-row {
	display: flex;
	align-items: center;
	gap: 0.4rem;
	padding: 0.5rem 0.4rem 0.5rem 0.7rem;
	border-radius: 0.8rem;
	font-size: 0.85rem;
	font-weight: 600;
}

.run-row.primary {
	background: rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.08);
}

@media (prefers-reduced-motion: reduce) {
	.pulse::after {
		animation: none;
	}
	.run-pill,
	.run-btn {
		transition: none;
	}
}
</style>
