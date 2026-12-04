<template>
	<div class="ih">
		<img v-if="iconSrc" :src="iconSrc" :alt="instance.name" class="ih-icon" />
		<div v-else class="ih-icon ih-icon--empty" aria-hidden="true">
			{{ instance.name.slice(0, 2).toUpperCase() }}
		</div>

		<div class="ih-main">
			<div class="ih-eyebrow">
				<span>{{ loaderLabel }}</span>
				<span v-if="instance.launch_blocked" class="ih-badge ih-badge--orange">
					<LockIcon aria-hidden="true" /> Locked
				</span>
				<span
					v-else-if="instance.shared_instance && !instance.quarantined"
					v-tooltip="sharedInstanceTooltip"
					class="ih-badge ih-badge--blue"
				>
					Shared <UnknownIcon aria-hidden="true" />
				</span>
			</div>
			<h1>{{ instance.name }}</h1>
			<InstanceHeaderServerMetadata
				v-if="isServerInstance"
				:loading-server-ping="loadingServerPing"
				:players-online="playersOnline"
				:status-online="statusOnline"
				:hosting-status="hostingStatus"
				:ping="ping"
				:minecraft-server="minecraftServer"
				:show-instance-play-time="showInstancePlayTime"
				:playtime-label="playtimeLabel ?? formatMessage(messages.neverPlayed)"
			/>
			<div v-else class="ih-meta">
				<span v-if="showInstancePlayTime && playtimeLabel" class="ih-chip">
					<TimerIcon aria-hidden="true" /> {{ playtimeLabel }} played
				</span>
				<span class="ih-chip">
					<ClockIcon aria-hidden="true" />
					{{
						instance.last_played
							? `${formatMessage(messages.lastPlayed)} ${dayjs(instance.last_played).fromNow()}`
							: formatMessage(messages.neverPlayed)
					}}
				</span>
			</div>
		</div>

		<div class="ih-actions">
			<button
				v-if="playing"
				class="ih-play ih-play--stop"
				:disabled="stopping"
				@click="emit('stop')"
			>
				<StopCircleIcon aria-hidden="true" />
				{{ stopping ? formatMessage(messages.stopping) : formatMessage(commonMessages.stopButton) }}
			</button>
			<button v-else-if="isInstalling" class="ih-play" disabled>
				{{ formatMessage(commonMessages.installingLabel) }}
			</button>
			<button
				v-else-if="instance.launch_blocked"
				v-tooltip="formatMessage(messages.lockedPlayTooltip)"
				class="ih-play"
				disabled
			>
				<PlayIcon aria-hidden="true" />
				{{ formatMessage(commonMessages.playButton) }}
			</button>
			<button
				v-else-if="instance.install_stage !== 'installed'"
				class="ih-play"
				@click="emit('repair')"
			>
				<DownloadIcon aria-hidden="true" />
				{{ formatMessage(messages.repair) }}
			</button>
			<button
				v-else-if="!loading"
				class="ih-play"
				@click="emit(isServerInstance ? 'playServer' : 'play')"
			>
				<PlayIcon aria-hidden="true" />
				{{ formatMessage(commonMessages.playButton) }}
			</button>
			<button v-else class="ih-play" disabled>{{ formatMessage(messages.starting) }}</button>

			<button
				v-if="isServerInstance && !playing && !loading"
				v-tooltip="formatMessage(messages.launchInstance)"
				class="ih-round"
				:aria-label="formatMessage(messages.launchInstance)"
				@click="emit('play')"
			>
				<BoxIcon aria-hidden="true" />
			</button>
			<button
				v-tooltip="formatMessage(messages.instanceSettings)"
				class="ih-round"
				:aria-label="formatMessage(messages.instanceSettings)"
				@click="emit('settings')"
			>
				<SettingsIcon aria-hidden="true" />
			</button>
			<TeleportOverflowMenu
				class="ih-more"
				type="quiet"
				size="xl"
				:label="formatMessage(messages.moreActions)"
				:tooltip="formatMessage(messages.moreActions)"
				:options="moreActions"
			>
				<MoreVerticalIcon />
			</TeleportOverflowMenu>
		</div>
	</div>
</template>

<script setup lang="ts">
import type { Labrinth, SharedInstances } from '@modrinth/api-client'
import {
	BoxIcon,
	ClockIcon,
	DownloadIcon,
	ExternalIcon,
	EyeIcon,
	EyeOffIcon,
	FolderOpenIcon,
	LockIcon,
	MoreVerticalIcon,
	PackageIcon,
	PlayIcon,
	ReportIcon,
	SettingsIcon,
	StopCircleIcon,
	TimerIcon,
	UnknownIcon,
} from '@modrinth/assets'
import {
	type ButtonMenuOption,
	commonMessages,
	defineMessages,
	formatLoaderLabel,
	type ServerLoader,
	TeleportOverflowMenu,
	useVIntl,
} from '@modrinth/ui'
import dayjs from 'dayjs'
import relativeTime from 'dayjs/plugin/relativeTime'
import { computed } from 'vue'

import { libraryInstanceMessages } from '@/features/library/messages'
import type { GameInstance } from '@/helpers/types'

import InstanceHeaderServerMetadata from './instance-page-header-server-metadata.vue'

const messages = defineMessages({
	createShortcut: {
		id: 'instance.action.create-shortcut',
		defaultMessage: 'Create shortcut',
	},
	exportModpack: {
		id: 'instance.action.export-modpack',
		defaultMessage: 'Export modpack',
	},
	instanceSettings: {
		id: 'instance.action.settings',
		defaultMessage: 'Instance settings',
	},
	launchInstance: {
		id: 'instance.action.launch-instance',
		defaultMessage: 'Launch instance',
	},
	moreActions: {
		id: 'instance.action.more-actions',
		defaultMessage: 'More actions',
	},
	neverPlayed: {
		id: 'instance.playtime.never-played',
		defaultMessage: 'Never played',
	},
	lastPlayed: {
		id: 'instance.last-played',
		defaultMessage: 'Last played',
	},
	openFolder: {
		id: 'instance.action.open-folder',
		defaultMessage: 'Open folder',
	},
	repair: {
		id: 'instance.action.repair',
		defaultMessage: 'Repair',
	},
	lockedPlayTooltip: {
		id: 'instance.locked.play-tooltip',
		defaultMessage: 'This instance has been locked',
	},
	starting: {
		id: 'instance.action.starting',
		defaultMessage: 'Starting...',
	},
	stopping: {
		id: 'instance.action.stopping',
		defaultMessage: 'Stopping...',
	},
	sharedInstanceTooltip: {
		id: 'instance.shared-instance.tooltip',
		defaultMessage: "This instance's content is being managed by someone else.",
	},
	sharedInstanceOwnerTooltip: {
		id: 'instance.shared-instance.owner-tooltip',
		defaultMessage: "This instance's content is being shared to other users.",
	},
})

const props = withDefaults(
	defineProps<{
		instance: GameInstance
		iconSrc?: string | null
		isServerInstance?: boolean
		showInstancePlayTime?: boolean
		timePlayed?: number
		playing?: boolean
		loading?: boolean
		stopping?: boolean
		loadingServerPing?: boolean
		playersOnline?: number
		hostingStatus?: SharedInstances.Instances.v1.OnlineStatus
		statusOnline?: boolean
		ping?: number
		minecraftServer?: Labrinth.Projects.v3.Project['minecraft_server']
		canHideFromLibrary?: boolean
		hiddenFromLibrary?: boolean
	}>(),
	{
		iconSrc: null,
		isServerInstance: false,
		showInstancePlayTime: false,
		timePlayed: 0,
		playing: false,
		loading: false,
		stopping: false,
		loadingServerPing: false,
		playersOnline: undefined,
		statusOnline: false,
		hostingStatus: undefined,
		ping: undefined,
		minecraftServer: undefined,
		canHideFromLibrary: false,
		hiddenFromLibrary: false,
	},
)

const emit = defineEmits<{
	repair: []
	stop: []
	play: []
	playServer: []
	settings: []
	openFolder: []
	export: []
	createShortcut: []
	toggleHidden: []
	report: [event?: MouseEvent]
}>()

dayjs.extend(relativeTime)

const installingStages = ['installing', 'pack_installing', 'minecraft_installing']

const { formatMessage } = useVIntl()

const isInstalling = computed(() => installingStages.includes(props.instance.install_stage))

const loaderDisplayName = computed(() => formatLoaderLabel(props.instance.loader) as ServerLoader)
const loaderLabel = computed(() =>
	[loaderDisplayName.value, props.instance.game_version].filter(Boolean).join(' '),
)
const sharedInstanceTooltip = computed(() =>
	formatMessage(
		props.instance.shared_instance?.role === 'owner'
			? messages.sharedInstanceOwnerTooltip
			: messages.sharedInstanceTooltip,
	),
)
const playtimeLabel = computed(() => {
	const seconds = Math.floor(props.timePlayed)
	if (seconds <= 0) {
		return undefined
	}

	const hours = Math.floor(seconds / 3600)
	if (hours >= 1) {
		return `${hours} hour${hours > 1 ? 's' : ''}`
	}

	const minutes = Math.floor(seconds / 60)
	if (minutes >= 1) {
		return `${minutes} minute${minutes > 1 ? 's' : ''}`
	}

	return `${seconds} second${seconds === 1 ? '' : 's'}`
})
const moreActions = computed<ButtonMenuOption[]>(() => {
	const actions: ButtonMenuOption[] = [
		{
			id: 'open-folder',
			label: formatMessage(messages.openFolder),
			icon: FolderOpenIcon,
			action: () => emit('openFolder'),
		},
	]

	if (!props.instance.quarantined) {
		actions.push({
			id: 'export-mrpack',
			label: formatMessage(messages.exportModpack),
			icon: PackageIcon,
			action: () => emit('export'),
		})
	}

	if (!props.instance.launch_blocked) {
		actions.push({
			id: 'create-shortcut',
			label: formatMessage(messages.createShortcut),
			icon: ExternalIcon,
			action: () => emit('createShortcut'),
		})
	}

	if (props.canHideFromLibrary) {
		actions.push(
			props.hiddenFromLibrary
				? {
						id: 'show-in-library',
						label: formatMessage(libraryInstanceMessages.showInLibrary),
						icon: EyeIcon,
						action: () => emit('toggleHidden'),
					}
				: {
						id: 'hide-from-library',
						label: formatMessage(libraryInstanceMessages.hideFromLibrary),
						icon: EyeOffIcon,
						action: () => emit('toggleHidden'),
					},
		)
	}

	if (props.instance.shared_instance?.role === 'member') {
		actions.push(
			{ type: 'divider' },
			{
				id: 'report-shared-instance',
				label: formatMessage(commonMessages.reportButton),
				icon: ReportIcon,
				tone: 'red',
				action: (event) => emit('report', event),
			},
		)
	}

	return actions
})
</script>

<style scoped>
.ih {
	--ease: cubic-bezier(0.22, 1, 0.36, 1);
	display: flex;
	align-items: flex-end;
	gap: 1.6rem;
	width: 100%;
}

.ih-icon {
	flex: none;
	width: 7.5rem;
	height: 7.5rem;
	border-radius: 1.6rem;
	object-fit: cover;
	image-rendering: pixelated;
	filter: drop-shadow(0 14px 26px rgba(0, 0, 0, 0.55));
}

.ih-icon--empty {
	display: grid;
	place-items: center;
	font-size: 2.2rem;
	font-weight: 800;
	color: #000;
	background: linear-gradient(160deg, var(--ouro-lime, #4dff00), var(--ouro-lime-pale, #d8ffa8));
}

.ih-main {
	min-width: 0;
	flex: 1;
}

.ih-eyebrow {
	display: flex;
	align-items: center;
	gap: 0.6rem;
	font-size: 0.72rem;
	font-weight: 700;
	letter-spacing: 0.16em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f);
}

.ih-badge {
	display: inline-flex;
	align-items: center;
	gap: 0.3rem;
	padding: 0.15rem 0.55rem;
	border-radius: 999px;
	letter-spacing: 0.04em;
	text-transform: none;
	font-size: 0.75rem;
}

.ih-badge svg {
	width: 0.85rem;
	height: 0.85rem;
}

.ih-badge--orange {
	background: rgba(255, 170, 60, 0.14);
	color: var(--color-orange, #ffaa3c);
}

.ih-badge--blue {
	background: rgba(90, 160, 255, 0.14);
	color: var(--color-blue, #5aa0ff);
}

h1 {
	margin: 0.4rem 0 0.7rem;
	font-size: clamp(2.2rem, 4.4vw, 3.4rem);
	line-height: 1;
	font-weight: 800;
	letter-spacing: -0.03em;
	color: var(--color-contrast);
	overflow-wrap: anywhere;
}

.ih-meta {
	display: flex;
	flex-wrap: wrap;
	gap: 0.5rem;
}

.ih-chip {
	display: inline-flex;
	align-items: center;
	gap: 0.4rem;
	height: 1.9rem;
	padding: 0 0.75rem;
	border-radius: 999px;
	font-size: 0.8rem;
	font-weight: 600;
	color: var(--color-secondary);
	background: rgba(255, 255, 255, 0.06);
	border: 1px solid rgba(255, 255, 255, 0.08);
}

.ih-chip svg {
	width: 0.9rem;
	height: 0.9rem;
}

.ih-actions {
	flex: none;
	display: flex;
	align-items: center;
	gap: 0.5rem;
}

.ih-play {
	display: inline-flex;
	align-items: center;
	gap: 0.55rem;
	height: 3.4rem;
	padding: 0 2rem;
	border: none;
	border-radius: 999px;
	font-size: 1rem;
	font-weight: 800;
	letter-spacing: 0.06em;
	text-transform: uppercase;
	color: #000;
	background: #f7f7f8;
	cursor: pointer;
	transition: box-shadow 0.25s var(--ease);
}

.ih-play svg {
	width: 18px;
	height: 18px;
}

.ih-play:hover:not(:disabled) {
	box-shadow: 0 0 0 5px rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.25);
}

.ih-play:disabled {
	opacity: 0.6;
	cursor: default;
}

.ih-play--stop {
	background: var(--color-red, #ff496e);
}

.ih-round,
.ih-more :deep(button) {
	display: grid;
	place-items: center;
	width: 3.4rem !important;
	height: 3.4rem !important;
	padding: 0 !important;
	border-radius: 999px !important;
	color: var(--color-contrast) !important;
	background: rgba(255, 255, 255, 0.06) !important;
	border: 1px solid rgba(255, 255, 255, 0.12) !important;
	backdrop-filter: blur(8px);
	cursor: pointer;
	transition: background 0.2s var(--ease);
}

.ih-round:hover,
.ih-more :deep(button:hover) {
	background: rgba(255, 255, 255, 0.12) !important;
}

.ih-round svg,
.ih-more :deep(svg) {
	width: 19px;
	height: 19px;
}

@media (max-width: 900px) {
	.ih {
		flex-wrap: wrap;
	}
	.ih-icon {
		width: 5rem;
		height: 5rem;
	}
}
</style>
