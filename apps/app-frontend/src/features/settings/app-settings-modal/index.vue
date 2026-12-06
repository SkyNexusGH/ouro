<script setup lang="ts">
import {
	CodeIcon,
	CoffeeIcon,
	EyeOffIcon,
	GaugeIcon,
	LanguagesIcon,
	LightBulbIcon,
	PaintbrushIcon,
	RefreshCwIcon,
	SearchIcon,
	Settings2Icon,
	ShieldIcon,
	ToggleRightIcon,
	WindowIcon,
	WrenchIcon,
	XIcon,
} from '@modrinth/assets'
import {
	commonMessages,
	commonSettingsMessages,
	defineMessage,
	defineMessages,
	injectNotificationManager,
	ProgressBar,
	useVIntl,
} from '@modrinth/ui'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { getVersion } from '@tauri-apps/api/app'
import { platform as getOsPlatform, version as getOsVersion } from '@tauri-apps/plugin-os'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { useRoute } from 'vue-router'

import OuroMark from '@/components/ui/OuroMark.vue'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import PrivacySettings from '@/features/settings/account/privacy-settings.vue'
import AppearanceSettings from '@/features/settings/display/appearance-settings.vue'
import BehaviorSettings from '@/features/settings/display/behavior-settings.vue'
import FeatureFlagSettings from '@/features/settings/display/feature-flag-settings.vue'
import FeaturesSettings from '@/features/settings/display/features-settings.vue'
import LanguageSettings from '@/features/settings/display/language-settings.vue'
import JavaAndMemorySettings from '@/features/settings/instance-defaults/java-and-memory-settings/index.vue'
import LaunchHooksSettings from '@/features/settings/instance-defaults/launch-hooks-settings.vue'
import SandboxSettings from '@/features/settings/instance-defaults/sandbox-settings.vue'
import WindowSettings from '@/features/settings/instance-defaults/window-settings.vue'
import type { InstanceDefaultsTab } from '@/features/settings/settings-actions'
import SyncingSettings from '@/features/settings/syncing/syncing-settings.vue'
import ResourceManagementSettings from '@/features/settings/system/resource-management-settings/index.vue'
import TroubleshootingSettings from '@/features/settings/system/troubleshooting-settings.vue'
import { appSettingsKeys, appSettingsQueryOptions, set } from '@/helpers/settings.ts'
import { injectAppUpdateDownloadProgress } from '@/providers/download-progress.ts'

import { provideAppSettingsModal } from './context'

// TODO: Apply COMPONENT_STRUCTURE.md here and extract out common setting option components
const appSettings = useAppSettings()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const queryClient = useQueryClient()

const devModeCounter = ref(0)

const developerModeEnabled = defineMessage({
	id: 'app.settings.developer-mode-enabled',
	defaultMessage: 'Developer mode enabled.',
})

const tabCategories = defineMessages({
	display: {
		id: 'settings.sidebar.label.display',
		defaultMessage: 'Display',
	},
	account: {
		id: 'settings.sidebar.label.account',
		defaultMessage: 'Account',
	},
	instanceDefaults: {
		id: 'app.settings.sidebar.label.instance-defaults',
		defaultMessage: 'Instance defaults',
	},
	system: {
		id: 'app.settings.sidebar.label.system',
		defaultMessage: 'System',
	},
})

const tabs = [
	{
		name: defineMessage({
			id: 'app.settings.tabs.appearance',
			defaultMessage: 'Appearance',
		}),
		category: tabCategories.display,
		icon: PaintbrushIcon,
		content: AppearanceSettings,
		description: 'Theme, accent colour and what’s behind the app.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.features',
			defaultMessage: 'Features',
		}),
		category: tabCategories.display,
		icon: LightBulbIcon,
		content: FeaturesSettings,
		description: 'Turn Ouro’s extra features on or off.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.behavior',
			defaultMessage: 'Behavior',
		}),
		category: tabCategories.display,
		icon: Settings2Icon,
		content: BehaviorSettings,
		description: 'How Ouro acts when you play, and which warnings you see.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.language',
			defaultMessage: 'Language',
		}),
		category: tabCategories.display,
		icon: LanguagesIcon,
		content: LanguageSettings,
		description: 'The language Ouro uses.',
	},
	{
		name: commonSettingsMessages.featureFlags,
		category: tabCategories.display,
		icon: ToggleRightIcon,
		content: FeatureFlagSettings,
		description: 'Experimental switches for testing.',
		developerOnly: true,
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.sandbox',
			defaultMessage: 'Sandboxing',
		}),
		category: tabCategories.instanceDefaults,
		icon: ShieldIcon,
		content: SandboxSettings,
		description: 'Keep instances from touching files they shouldn’t.',
		badge: commonMessages.beta,
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.java-and-memory',
			defaultMessage: 'Java and memory',
		}),
		category: tabCategories.instanceDefaults,
		icon: CoffeeIcon,
		content: JavaAndMemorySettings,
		description: 'Which Java runs your game and how much memory it gets.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.window',
			defaultMessage: 'Window',
		}),
		category: tabCategories.instanceDefaults,
		icon: WindowIcon,
		content: WindowSettings,
		description: 'The game window’s size and fullscreen.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.launch-hooks',
			defaultMessage: 'Launch hooks',
		}),
		category: tabCategories.instanceDefaults,
		icon: CodeIcon,
		content: LaunchHooksSettings,
		description: 'Commands that run before and after the game.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.syncing',
			defaultMessage: 'Syncing',
		}),
		category: tabCategories.instanceDefaults,
		icon: RefreshCwIcon,
		content: SyncingSettings,
		description: 'Share options, servers and packs between instances.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.resources',
			defaultMessage: 'Resources',
		}),
		category: tabCategories.system,
		icon: GaugeIcon,
		content: ResourceManagementSettings,
		description: 'Downloads, cache and where Ouro keeps its files.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.troubleshooting',
			defaultMessage: 'Troubleshooting',
		}),
		category: tabCategories.system,
		icon: WrenchIcon,
		content: TroubleshootingSettings,
		description: 'Logs, repairs and tools for when something breaks.',
	},
	{
		name: defineMessage({
			id: 'app.settings.tabs.privacy',
			defaultMessage: 'Privacy',
		}),
		category: tabCategories.system,
		icon: EyeOffIcon,
		content: PrivacySettings,
		description: 'What Ouro shares, and what stays on your computer.',
	},
]

const availableTabs = computed(() =>
	tabs.filter((tab) => !tab.developerOnly || appSettings.devMode),
)

// Ouro: our own full-window settings page instead of the shared tabbed modal.
const open = ref(false)
const selectedTab = ref(0)
const query = ref('')
const dialog = ref<HTMLElement | null>(null)
const contentScroll = ref<HTMLElement | null>(null)

const filteredTabs = computed(() => {
	const q = query.value.trim().toLowerCase()
	return availableTabs.value
		.map((tab, index) => ({ tab, index }))
		.filter(
			({ tab }) =>
				!q ||
				formatMessage(tab.name).toLowerCase().includes(q) ||
				(tab.description ?? '').toLowerCase().includes(q),
		)
})

const groups = computed(() => {
	const out: { label: string; items: { tab: (typeof tabs)[number]; index: number }[] }[] = []
	for (const item of filteredTabs.value) {
		const label = formatMessage(item.tab.category)
		const last = out[out.length - 1]
		if (last && last.label === label) last.items.push(item)
		else out.push({ label, items: [item] })
	}
	return out
})

const currentTab = computed(() => availableTabs.value[selectedTab.value])

function setTab(index: number) {
	selectedTab.value = Math.max(0, Math.min(index, availableTabs.value.length - 1))
	nextTick(() => contentScroll.value?.scrollTo({ top: 0 }))
}

function openAt(index?: number) {
	if (index !== undefined) setTab(index)
	query.value = ''
	open.value = true
	nextTick(() => dialog.value?.focus({ preventScroll: true }))
}

function close(): boolean {
	if (!open.value) return false
	open.value = false
	return true
}

function onKeydown(event: KeyboardEvent) {
	// Let open pop-ups (dropdowns, dialogs) handle Escape first.
	if (event.key !== 'Escape' || !open.value) return
	if (document.querySelector('.modal-container.shown')) return
	close()
}
window.addEventListener('keydown', onKeydown)
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))

// Clicking the main menu while settings are open goes to that page.
const route = useRoute()
watch(
	() => route.fullPath,
	() => close(),
)

provideAppSettingsModal({
	close,
})

function show() {
	openAt()
}

// Ouro: there's no Modrinth profile tab; just open Settings.
function showProfile(): void {
	openAt()
}

function showFeatureFlags(): void {
	const featureFlagsTabIndex = availableTabs.value.findIndex(
		(tab) => tab.content === FeatureFlagSettings,
	)
	openAt(featureFlagsTabIndex >= 0 ? featureFlagsTabIndex : undefined)
}

function showSyncedOptions(): void {
	const syncedOptionsTabIndex = availableTabs.value.findIndex(
		(tab) => tab.content === SyncingSettings,
	)
	openAt(syncedOptionsTabIndex >= 0 ? syncedOptionsTabIndex : undefined)
}

function showInstanceDefaults(tab: InstanceDefaultsTab): void {
	const content = {
		sandbox: SandboxSettings,
		java: JavaAndMemorySettings,
		window: WindowSettings,
		hooks: LaunchHooksSettings,
	}[tab]
	const tabIndex = availableTabs.value.findIndex((tab) => tab.content === content)
	openAt(tabIndex >= 0 ? tabIndex : undefined)
}

defineExpose({ show, showProfile, showFeatureFlags, showSyncedOptions, showInstanceDefaults })

const { progress, version: downloadingVersion } = injectAppUpdateDownloadProgress()

const { data: appInfo } = useQuery({
	queryKey: ['app-info'],
	networkMode: 'always',
	queryFn: async () => ({
		version: await getVersion(),
		osPlatform: getOsPlatform(),
		osVersion: getOsVersion(),
	}),
	staleTime: Infinity,
})

const developerModeMutation = useMutation({
	networkMode: 'always',
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	mutationFn: async (enabled: boolean) => {
		const settings = await queryClient.fetchQuery(appSettingsQueryOptions())
		const nextSettings = { ...settings, developer_mode: enabled }
		await set(nextSettings)
		return nextSettings
	},
	onMutate: () => queryClient.cancelQueries({ queryKey: appSettingsKeys.all }),
	onSuccess: (settings) => {
		const previous = availableTabs.value[selectedTab.value]

		queryClient.setQueryData(appSettingsKeys.all, settings)
		appSettings.devMode = settings.developer_mode

		const selectedTabIndex = previous ? availableTabs.value.indexOf(previous) : -1
		setTab(selectedTabIndex >= 0 ? selectedTabIndex : 0)
	},
	onError: handleError,
	onSettled: () => queryClient.invalidateQueries({ queryKey: appSettingsKeys.all }),
})

function devModeCount() {
	if (developerModeMutation.isPending.value) return
	devModeCounter.value++
	if (devModeCounter.value > 5) {
		devModeCounter.value = 0
		developerModeMutation.mutate(!appSettings.devMode)
	}
}

const messages = defineMessages({
	downloading: {
		id: 'app.settings.downloading',
		defaultMessage: 'Downloading v{version}',
	},
	appVersion: {
		id: 'app.settings.app-version',
		defaultMessage: 'Ouro {version}',
	},
	macos: {
		id: 'app.settings.operating-system.macos',
		defaultMessage: 'macOS',
	},
	developerModeButtonLabel: {
		id: 'app.settings.developer-mode-button.label',
		defaultMessage: 'Toggle developer mode',
	},
})
</script>
<template>
	<Teleport to="body">
		<Transition name="ouro-settings">
			<div
				v-if="open"
				ref="dialog"
				tabindex="-1"
				class="ouro-settings"
				role="dialog"
				aria-modal="true"
				:aria-label="formatMessage(commonMessages.settingsLabel)"
			>
				<div class="os-wrap">
					<aside class="os-nav">
						<h1>{{ formatMessage(commonMessages.settingsLabel) }}</h1>
						<label class="os-search">
							<SearchIcon aria-hidden="true" />
							<input v-model="query" type="search" placeholder="Find a setting" />
						</label>
						<nav class="os-groups" aria-label="Settings sections">
							<div v-for="group in groups" :key="group.label" class="os-group">
								<div class="os-group-label">{{ group.label }}</div>
								<button
									v-for="{ tab, index } in group.items"
									:key="index"
									class="os-item"
									:class="{ on: index === selectedTab }"
									:aria-current="index === selectedTab ? 'page' : undefined"
									@click="setTab(index)"
								>
									<component :is="tab.icon" aria-hidden="true" />
									<span>{{ formatMessage(tab.name) }}</span>
									<em v-if="tab.badge">{{ formatMessage(tab.badge) }}</em>
								</button>
							</div>
							<p v-if="groups.length === 0" class="os-empty">No settings match "{{ query }}".</p>
						</nav>
						<footer class="os-foot">
							<div v-if="progress > 0 && progress < 1" class="mb-3">
								<p class="m-0 mb-2">
									{{ formatMessage(messages.downloading, { version: downloadingVersion }) }}
								</p>
								<ProgressBar :progress="progress" />
							</div>
							<p v-if="appSettings.devMode" class="text-brand font-semibold m-0 mb-2">
								{{ formatMessage(developerModeEnabled) }}
							</p>
							<div class="flex items-center gap-3">
								<button
									:aria-label="formatMessage(messages.developerModeButtonLabel)"
									:disabled="developerModeMutation.isPending.value"
									class="os-mark"
									:class="{ dev: appSettings.devMode }"
									@click="devModeCount"
								>
									<OuroMark class="w-7 h-7" />
								</button>
								<div v-if="appInfo">
									<p class="m-0">
										{{ formatMessage(messages.appVersion, { version: appInfo.version }) }}
									</p>
									<p class="m-0">
										<span v-if="appInfo.osPlatform === 'macos'">{{
											formatMessage(messages.macos)
										}}</span>
										<span v-else class="capitalize">{{ appInfo.osPlatform }}</span>
										{{ appInfo.osVersion }}
									</p>
								</div>
							</div>
						</footer>
					</aside>

					<main ref="contentScroll" class="os-main">
						<div v-if="currentTab" class="os-content">
							<header class="os-head">
								<span class="os-head-icon" aria-hidden="true">
									<component :is="currentTab.icon" />
								</span>
								<div>
									<h2>{{ formatMessage(currentTab.name) }}</h2>
									<p v-if="currentTab.description">{{ currentTab.description }}</p>
								</div>
							</header>
							<div class="os-body">
								<Suspense>
									<component :is="currentTab.content" :key="selectedTab" />
								</Suspense>
							</div>
						</div>
					</main>
				</div>

				<button
					class="os-close"
					:aria-label="formatMessage(commonMessages.closeButton)"
					@click="close"
				>
					<XIcon aria-hidden="true" />
				</button>
			</div>
		</Transition>
	</Teleport>
</template>

<style scoped>
.ouro-settings:focus {
	outline: none;
}

.ouro-settings {
	--ease: cubic-bezier(0.22, 1, 0.36, 1);
	position: fixed;
	inset: var(--top-bar-height, 3rem) 0 0 0;
	z-index: 60;
	overflow: hidden;
	background:
		radial-gradient(
			50% 40% at 85% 0%,
			rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.07),
			transparent 70%
		),
		#050605;
	border-top: 1px solid rgba(255, 255, 255, 0.06);
}

.os-wrap {
	display: grid;
	grid-template-columns: 15.5rem minmax(0, 1fr);
	gap: 3rem;
	height: 100%;
	max-width: 74rem;
	margin: 0 auto;
	padding: 0 2.5rem;
}

/* ---------- left column ---------- */
.os-nav {
	display: flex;
	flex-direction: column;
	min-height: 0;
	padding: 2rem 0 1.25rem;
}

.os-nav h1 {
	margin: 0 0 1rem;
	font-size: 2rem;
	font-weight: 800;
	letter-spacing: -0.03em;
	color: var(--color-contrast);
}

.os-search {
	display: flex;
	align-items: center;
	gap: 0.5rem;
	height: 2.4rem;
	padding: 0 0.85rem;
	margin-bottom: 1.1rem;
	border-radius: 999px;
	background: rgba(255, 255, 255, 0.05);
	border: 1px solid rgba(255, 255, 255, 0.08);
	color: var(--color-text-tertiary, #85858f);
}

.os-search:focus-within {
	border-color: rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.5);
}

.os-search svg {
	width: 1rem;
	height: 1rem;
	flex: none;
}

.os-search input {
	flex: 1;
	min-width: 0;
	border: none;
	outline: none;
	background: transparent;
	color: var(--color-contrast);
	font: inherit;
	font-size: 0.88rem;
}

.os-groups {
	flex: 1;
	min-height: 0;
	overflow-y: auto;
	margin: 0 -0.4rem;
	padding: 0 0.4rem;
	scrollbar-width: thin;
}

.os-group + .os-group {
	margin-top: 1rem;
}

.os-group-label {
	padding: 0 0.75rem 0.35rem;
	font-size: 0.68rem;
	font-weight: 700;
	letter-spacing: 0.16em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f);
}

.os-item {
	display: flex;
	align-items: center;
	gap: 0.65rem;
	width: 100%;
	height: 2.4rem;
	padding: 0 0.8rem;
	border: none;
	border-radius: 999px;
	background: transparent;
	color: var(--color-secondary);
	font: inherit;
	font-size: 0.92rem;
	font-weight: 600;
	text-align: left;
	cursor: pointer;
	transition:
		background 0.2s var(--ease),
		color 0.2s var(--ease);
}

.os-item svg {
	width: 1.05rem;
	height: 1.05rem;
	flex: none;
}

.os-item:hover:not(.on) {
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
}

.os-item.on {
	background: #f7f7f8;
	color: #000;
}

.os-item em {
	margin-left: auto;
	padding: 0.05rem 0.45rem;
	border-radius: 999px;
	font-style: normal;
	font-size: 0.68rem;
	font-weight: 700;
	background: rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.15);
	color: var(--color-brand);
}

.os-item.on em {
	background: rgba(0, 0, 0, 0.1);
	color: #000;
}

.os-empty {
	padding: 0 0.75rem;
	font-size: 0.85rem;
	color: var(--color-text-tertiary, #85858f);
}

.os-foot {
	padding-top: 1rem;
	font-size: 0.8rem;
	color: var(--color-text-tertiary, #85858f);
}

.os-mark {
	padding: 0;
	border: none;
	background: transparent;
	color: var(--color-secondary);
	cursor: pointer;
}

.os-mark.dev {
	color: var(--color-brand);
}

/* ---------- right column ---------- */
.os-main {
	min-height: 0;
	overflow-y: auto;
	scrollbar-width: thin;
	scrollbar-color: #2a2a31 transparent;
}

.os-content {
	max-width: 52rem;
	padding: 2.4rem 0 4rem;
}

.os-head {
	display: flex;
	align-items: center;
	gap: 1rem;
	margin-bottom: 1.75rem;
}

.os-head-icon {
	display: grid;
	place-items: center;
	flex: none;
	width: 3.1rem;
	height: 3.1rem;
	border-radius: 16px;
	background: linear-gradient(160deg, var(--ouro-lime, #4dff00), var(--ouro-lime-pale, #d8ffa8));
	color: #000;
}

.os-head-icon :deep(svg) {
	width: 1.4rem;
	height: 1.4rem;
}

.os-head h2 {
	margin: 0;
	font-size: 1.75rem;
	font-weight: 800;
	letter-spacing: -0.025em;
	color: var(--color-contrast);
}

.os-head p {
	margin: 0.15rem 0 0;
	font-size: 0.9rem;
	color: var(--color-secondary);
}

.os-close {
	position: absolute;
	top: 1.4rem;
	right: 1.5rem;
	display: grid;
	place-items: center;
	width: 2.5rem;
	height: 2.5rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.1);
	background: rgba(255, 255, 255, 0.05);
	color: var(--color-contrast);
	cursor: pointer;
	transition: background 0.2s var(--ease);
}

.os-close:hover {
	background: rgba(255, 255, 255, 0.12);
}

.os-close svg {
	width: 1.1rem;
	height: 1.1rem;
}

.os-item:focus-visible,
.os-close:focus-visible,
.os-mark:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

/* ---------- the settings inside each tab ----------
   Sections made of toggle rows become one card with hairline dividers. */
.os-body :deep(section) {
	margin: 0 !important;
	padding: 0 !important;
	border: none !important;
}

.os-body :deep(section + section) {
	margin-top: 1.75rem !important;
}

.os-body :deep(section > h2) {
	margin: 0 0 0.6rem 0.25rem !important;
	font-size: 0.72rem !important;
	font-weight: 700 !important;
	letter-spacing: 0.16em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f) !important;
}

/* Every setting row (title + description + control) is its own small card. */
.os-body :deep(div.justify-between:has(> div > :is(h2, h3))) {
	padding: 0.95rem 1.2rem;
	border-radius: 18px;
	border: 1px solid rgba(255, 255, 255, 0.07);
	background: linear-gradient(180deg, rgba(255, 255, 255, 0.035), rgba(255, 255, 255, 0.015));
}

.os-body :deep(div:has(> div.justify-between:has(> div > :is(h2, h3)))) {
	gap: 0.55rem !important;
}

.os-body :deep(div.justify-between:has(> div > :is(h2, h3)) :is(h2, h3)) {
	font-size: 0.98rem !important;
	font-weight: 650 !important;
	letter-spacing: normal;
	text-transform: none;
	color: var(--color-contrast) !important;
}

.os-body :deep(div.justify-between:has(> div > :is(h2, h3)) p) {
	font-size: 0.85rem;
	color: var(--color-secondary);
}

.os-body :deep(div.justify-between + div.justify-between) {
	margin-top: 0.55rem;
}

.os-body :deep(h3) {
	font-size: 0.98rem !important;
	font-weight: 650 !important;
}

.os-body :deep(h3 + p),
.os-body :deep(h3 ~ p) {
	font-size: 0.85rem;
	color: var(--color-secondary);
}

/* ---------- open / close ---------- */
.ouro-settings-enter-active,
.ouro-settings-leave-active {
	transition:
		opacity 0.3s var(--ease),
		transform 0.4s var(--ease);
}

.ouro-settings-enter-from,
.ouro-settings-leave-to {
	opacity: 0;
	transform: translateY(16px);
}

@media (max-width: 900px) {
	.os-wrap {
		grid-template-columns: 12rem minmax(0, 1fr);
		gap: 1.5rem;
		padding: 0 1.25rem;
	}
}

@media (prefers-reduced-motion: reduce) {
	.ouro-settings-enter-active,
	.ouro-settings-leave-active {
		transition: opacity 0.2s;
	}
	.ouro-settings-enter-from,
	.ouro-settings-leave-to {
		transform: none;
	}
	.os-item,
	.os-close {
		transition: none;
	}
}
</style>
