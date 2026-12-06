<script setup lang="ts">
import { ChevronLeftIcon, ChevronRightIcon, SettingsIcon } from '@modrinth/assets'
import { defineMessages, useVIntl } from '@modrinth/ui'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import OuroLogo from '@/components/ui/OuroLogo.vue'
import AccountsCard from '@/features/minecraft-accounts/accounts-card.vue'
import type { MinecraftAccountsActions } from '@/features/minecraft-accounts/context'

import AppActionBar from './action-bar.vue'
import WindowControls from './window-controls.vue'

const props = defineProps<{
	canNavigateBack: boolean
	canNavigateForward: boolean
	showSkins?: boolean
	showScreenshots?: boolean
	/** Transparent bar that floats over a full-bleed page (Home). */
	overlay?: boolean
}>()

const emit = defineEmits<{
	openSettings: []
}>()

const route = useRoute()
const router = useRouter()
const { formatMessage } = useVIntl()
const messages = defineMessages({
	goBack: { id: 'app.navigation.go-back', defaultMessage: 'Go back' },
	goForward: { id: 'app.navigation.go-forward', defaultMessage: 'Go forward' },
	settings: { id: 'app.navigation.settings', defaultMessage: 'Settings' },
})

type NavLink = { id: string; label: string; to: string; active: () => boolean }

const links = computed<NavLink[]>(() => {
	const list: NavLink[] = [
		{
			id: 'play',
			label: 'Play',
			to: '/',
			active: () => route.path === '/' || route.path.startsWith('/instance'),
		},
		{
			id: 'discover',
			label: 'Discover',
			to: '/browse/modpack',
			active: () => route.path.startsWith('/browse') || route.path.startsWith('/project'),
		},
	]
	if (props.showSkins !== false) {
		list.push({
			id: 'skins',
			label: 'Skins',
			to: '/skins',
			active: () => route.path.startsWith('/skins'),
		})
	}
	if (props.showScreenshots) {
		list.push({
			id: 'screenshots',
			label: 'Screenshots',
			to: '/screenshots',
			active: () => route.path.startsWith('/screenshots'),
		})
	}
	return list
})

function go(link: NavLink) {
	if (route.path !== link.to) void router.push(link.to)
}

// The account switcher lives in the top bar; App provides its actions to the rest of the app.
const accounts = ref<InstanceType<typeof AccountsCard> | null>(null)
const minecraftAccounts = computed<MinecraftAccountsActions | null>(() => {
	const card = accounts.value
	if (!card) return null
	return {
		loginDisabled: card.loginDisabled,
		refreshValues: card.refreshValues,
		setEquippedSkin: card.setEquippedSkin,
		setLoginDisabled: card.setLoginDisabled,
		login: card.login,
	}
})
defineExpose({ minecraftAccounts })
</script>

<template>
	<div
		data-tauri-drag-region
		class="app-title-bar [grid-area:status] [.mac-traffic-lights_&]:pl-20"
		:class="{ overlay }"
	>
		<div data-tauri-drag-region class="side left">
			<OuroLogo class="ouro-brand shrink-0 pointer-events-none text-[1.7rem]" />
			<div class="history">
				<button
					:aria-label="formatMessage(messages.goBack)"
					:disabled="!canNavigateBack"
					@click="router.back()"
				>
					<ChevronLeftIcon aria-hidden="true" />
				</button>
				<button
					:aria-label="formatMessage(messages.goForward)"
					:disabled="!canNavigateForward"
					@click="router.forward()"
				>
					<ChevronRightIcon aria-hidden="true" />
				</button>
			</div>
		</div>

		<nav class="pill" aria-label="Main navigation">
			<button
				v-for="link in links"
				:key="link.id"
				:class="{ on: link.active() }"
				:aria-current="link.active() ? 'page' : undefined"
				@click="go(link)"
			>
				{{ link.label }}
			</button>
		</nav>

		<section data-tauri-drag-region class="side right">
			<Suspense>
				<AppActionBar />
			</Suspense>
			<Suspense>
				<AccountsCard ref="accounts" />
			</Suspense>
			<button
				v-tooltip="formatMessage(messages.settings)"
				class="settings-btn"
				:aria-label="formatMessage(messages.settings)"
				@click="emit('openSettings')"
			>
				<SettingsIcon aria-hidden="true" />
			</button>
			<WindowControls />
		</section>
	</div>
</template>

<style scoped>
.app-title-bar {
	--ease: cubic-bezier(0.22, 1, 0.36, 1);
	position: relative;
	z-index: 40;
	display: flex;
	align-items: center;
	height: var(--top-bar-height);
	padding-left: 0.9rem;
	padding-right: var(--window-controls-width, 0px);
	background: rgba(0, 0, 0, 0.72);
	backdrop-filter: blur(18px) saturate(1.2);
	border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	transition:
		background 0.4s var(--ease),
		border-color 0.4s var(--ease);
}

/* Home: the bar floats over the full-bleed hero. */
.app-title-bar.overlay {
	background: linear-gradient(180deg, rgba(0, 0, 0, 0.35), transparent);
	/* paint the fade over the border too, or its first row repeats as a dark line */
	background-origin: border-box;
	backdrop-filter: none;
	border-bottom-color: transparent;
}

.side {
	flex: 1;
	min-width: 0;
	display: flex;
	align-items: center;
	gap: 0.75rem;
}

.side.right {
	justify-content: flex-end;
	gap: 0.5rem;
}

.history {
	display: flex;
	gap: 0.25rem;
}

.history button {
	display: grid;
	place-items: center;
	width: 1.75rem;
	height: 1.75rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.1);
	background: rgba(255, 255, 255, 0.04);
	color: var(--color-contrast);
	cursor: pointer;
	transition: background 0.2s var(--ease);
}

.history button:hover:not(:disabled) {
	background: rgba(255, 255, 255, 0.1);
}

.history button:disabled {
	opacity: 0.3;
	cursor: default;
}

.history svg {
	width: 1rem;
	height: 1rem;
}

.settings-btn {
	display: grid;
	place-items: center;
	flex: none;
	width: 2.25rem;
	height: 2.25rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.1);
	background: rgba(20, 20, 22, 0.6);
	color: var(--color-secondary);
	cursor: pointer;
	transition:
		background 0.2s var(--ease),
		color 0.2s var(--ease);
}

.settings-btn:hover {
	background: rgba(255, 255, 255, 0.1);
	color: var(--color-contrast);
}

.settings-btn:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.settings-btn svg {
	width: 1.05rem;
	height: 1.05rem;
}

.pill {
	display: flex;
	gap: 0.25rem;
	padding: 0.3rem;
	border-radius: 999px;
	background: rgba(20, 20, 22, 0.6);
	border: 1px solid rgba(255, 255, 255, 0.08);
	backdrop-filter: blur(16px);
}

.pill button {
	padding: 0.4rem 1.1rem;
	border: none;
	border-radius: 999px;
	background: transparent;
	color: var(--color-secondary, #a3a8a2);
	font-weight: 700;
	font-size: 0.875rem;
	cursor: pointer;
	transition:
		background 0.25s var(--ease),
		color 0.25s var(--ease);
}

.pill button:hover:not(.on) {
	color: var(--color-contrast);
}

.pill button.on {
	background: #f7f7f8;
	color: #000;
}

.pill button:focus-visible,
.history button:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
	.app-title-bar,
	.pill button,
	.history button {
		transition: none;
	}
}
</style>
