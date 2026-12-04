<template>
	<button
		v-if="accounts.length === 0"
		class="acct-signin"
		:disabled="loginDisabled"
		@click="login()"
	>
		<LogInIcon v-if="!loginDisabled" aria-hidden="true" />
		<SpinnerIcon v-else class="animate-spin" aria-hidden="true" />
		{{ formatMessage(messages.signInToMinecraft) }}
	</button>
	<div v-else ref="root" class="acct">
		<button
			class="acct-trigger"
			:class="{ open }"
			:aria-expanded="open"
			:aria-label="formatMessage(messages.minecraftAccount)"
			@click="open = !open"
		>
			<Avatar
				size="26px"
				:src="
					selectedAccount ? avatarUrl : 'https://launcher-files.modrinth.com/assets/steve_head.png'
				"
			/>
			<span class="truncate">{{
				selectedAccount ? selectedAccount.profile.name : formatMessage(messages.selectAccount)
			}}</span>
			<ChevronDownIcon class="chev" aria-hidden="true" />
		</button>
		<Transition name="acct-pop">
			<div v-if="open" class="acct-panel">
				<div class="acct-label">{{ formatMessage(messages.minecraftAccount) }}</div>
				<template v-if="accounts.length > 0">
					<div
						v-for="account in accounts"
						:key="account.profile.id"
						class="flex gap-1 items-center"
					>
						<button
							class="flex items-center flex-shrink flex-grow overflow-clip gap-2 p-2 border-0 bg-transparent cursor-pointer button-base min-w-0"
							@click="setAccount(account)"
						>
							<RadioButtonCheckedIcon
								v-if="selectedAccount && selectedAccount.profile.id === account.profile.id"
								class="w-5 h-5 text-brand shrink-0"
							/>
							<RadioButtonIcon v-else class="w-5 h-5 text-secondary shrink-0" />
							<Avatar :src="getAccountAvatarUrl(account)" size="24px" />
							<p
								class="m-0 truncate min-w-0"
								:class="
									selectedAccount && selectedAccount.profile.id === account.profile.id
										? 'text-contrast font-semibold'
										: 'text-primary'
								"
							>
								{{ account.profile.name }}
							</p>
						</button>
						<IconButton
							v-tooltip="formatMessage(messages.removeAccount)"
							type="quiet"
							color="red"
							:label="formatMessage(messages.removeAccount)"
							class="mr-2 !bg-button-bg !text-primary ![box-shadow:var(--shadow-button)] hover:!bg-red focus-visible:!bg-red hover:!text-[var(--color-accent-contrast)] focus-visible:!text-[var(--color-accent-contrast)]"
							@click="logout(account.profile.id)"
						>
							<TrashIcon />
						</IconButton>
					</div>
				</template>
				<div class="flex flex-col gap-2 px-2 pt-2">
					<Button
						v-if="accounts.length > 0"
						class="w-full !bg-button-bg !text-primary ![box-shadow:var(--shadow-button)]"
						:disabled="loginDisabled"
						@click="login()"
					>
						<PlusIcon />
						{{ formatMessage(messages.addAccount) }}
					</Button>
				</div>
			</div>
		</Transition>
	</div>
</template>

<script setup lang="ts">
import {
	ChevronDownIcon,
	LogInIcon,
	PlusIcon,
	RadioButtonCheckedIcon,
	RadioButtonIcon,
	SpinnerIcon,
	TrashIcon,
} from '@modrinth/assets'
import {
	Avatar,
	Button,
	defineMessages,
	IconButton,
	injectNotificationManager,
	useVIntl,
} from '@modrinth/ui'
import { onClickOutside } from '@vueuse/core'
import type { Ref } from 'vue'
import { computed, onUnmounted, ref } from 'vue'

import { useAppEvent } from '@/composables/use-app-event'
import { handleSevereError } from '@/composables/use-error.js'
import {
	get_default_user,
	login as login_flow,
	remove_user,
	set_default_user,
	users,
} from '@/helpers/auth'
import type { Skin } from '@/helpers/skins'
import { get_available_skins } from '@/helpers/skins'
import { renderSkinHead } from '@/platform/app-lib/skins/commands'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()

const emit = defineEmits<{
	change: []
}>()

type MinecraftCredential = {
	profile: {
		id: string
		name: string
	}
}

const open = ref(false)
const root = ref<HTMLElement | null>(null)
onClickOutside(root, () => (open.value = false))

const accounts: Ref<MinecraftCredential[]> = ref([])
const loginDisabled = ref(false)
const defaultUser = ref<string | undefined>()
const equippedSkin = ref<Skin | null>(null)
const equippedHeadUrl = ref<string>()
let headRequest = 0

async function updateHeadUrl(skin: Skin | null) {
	const request = ++headRequest
	equippedHeadUrl.value = undefined
	if (!skin) return
	const url = await renderSkinHead(skin)
	if (request === headRequest) equippedHeadUrl.value = url
}

onUnmounted(() => {
	headRequest++
})

async function refreshValues() {
	defaultUser.value = await get_default_user().catch(handleError)
	const userList = await users().catch(handleError)
	accounts.value = Array.isArray(userList) ? [...userList] : []
	accounts.value.sort((a, b) => (a.profile?.name ?? '').localeCompare(b.profile?.name ?? ''))

	try {
		const skins = await get_available_skins()
		equippedSkin.value = skins.find((skin) => skin.is_equipped) ?? null

		await updateHeadUrl(equippedSkin.value)
	} catch {
		equippedSkin.value = null
		void updateHeadUrl(null)
	}
}

async function setEquippedSkin(skin: Skin) {
	equippedSkin.value = skin

	try {
		await updateHeadUrl(skin)
	} catch (error) {
		console.warn('Failed to get head render for equipped skin:', error)
	}
}

function setLoginDisabled(value: boolean) {
	loginDisabled.value = value
}

defineExpose({
	refreshValues,
	setEquippedSkin,
	setLoginDisabled,
	login,
	loginDisabled,
})

await refreshValues()

const selectedAccount = computed(() =>
	accounts.value.find((account) => account.profile.id === defaultUser.value),
)

const avatarUrl = computed(() => {
	if (equippedSkin.value?.texture_key) {
		const cachedUrl = equippedHeadUrl.value
		if (cachedUrl) {
			return cachedUrl
		}
		return `https://mc-heads.net/avatar/${equippedSkin.value.texture_key}/128`
	}
	if (selectedAccount.value?.profile?.id) {
		return `https://mc-heads.net/avatar/${selectedAccount.value.profile.id}/128`
	}
	return 'https://launcher-files.modrinth.com/assets/steve_head.png'
})

function getAccountAvatarUrl(account: MinecraftCredential) {
	if (
		account.profile.id === selectedAccount.value?.profile?.id &&
		equippedSkin.value?.texture_key
	) {
		const cachedUrl = equippedHeadUrl.value
		if (cachedUrl) {
			return cachedUrl
		}
	}
	return `https://mc-heads.net/avatar/${account.profile.id}/128`
}

async function setAccount(account: MinecraftCredential) {
	defaultUser.value = account.profile.id
	await set_default_user(account.profile.id).catch(handleError)
	await refreshValues()
	emit('change')
}

async function login() {
	loginDisabled.value = true
	const loggedIn = await login_flow().catch(handleSevereError)

	if (loggedIn) {
		await setAccount(loggedIn)
	}

	loginDisabled.value = false
}

async function logout(id: string) {
	await remove_user(id).catch(handleError)
	await refreshValues()
	if (!selectedAccount.value && accounts.value.length > 0) {
		await setAccount(accounts.value[0])
	} else {
		emit('change')
	}
}

useAppEvent('process', async (e) => {
	if (e.event === 'launched') {
		await refreshValues()
	}
})

const messages = defineMessages({
	notSignedIn: {
		id: 'minecraft-account.not-signed-in',
		defaultMessage: 'Not signed in',
	},
	addAccount: {
		id: 'minecraft-account.add-account',
		defaultMessage: 'Add account',
	},
	removeAccount: {
		id: 'minecraft-account.remove-account',
		defaultMessage: 'Remove account',
	},
	selectAccount: {
		id: 'minecraft-account.select-account',
		defaultMessage: 'Select account',
	},
	minecraftAccount: {
		id: 'minecraft-account.label',
		defaultMessage: 'Minecraft account',
	},
	signInToMinecraft: {
		id: 'minecraft-account.sign-in',
		defaultMessage: 'Sign in to Minecraft',
	},
})
</script>

<style scoped>
.acct {
	position: relative;
}

.acct-trigger,
.acct-signin {
	display: inline-flex;
	align-items: center;
	gap: 0.5rem;
	max-width: 13rem;
	height: 2.25rem;
	padding: 0 0.7rem 0 0.3rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.1);
	background: rgba(20, 20, 22, 0.6);
	color: var(--color-contrast);
	font-weight: 700;
	font-size: 0.85rem;
	cursor: pointer;
	transition: background 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}

.acct-signin {
	padding: 0 0.9rem;
	background: #f7f7f8;
	color: #000;
	border: none;
}

.acct-trigger:hover,
.acct-trigger.open {
	background: rgba(255, 255, 255, 0.1);
}

.acct-trigger :deep(.avatar),
.acct-trigger :deep(img) {
	border-radius: 999px;
}

.acct-signin svg {
	width: 1rem;
	height: 1rem;
}

.chev {
	width: 0.9rem;
	height: 0.9rem;
	flex: none;
	color: var(--color-secondary);
	transition: transform 0.3s cubic-bezier(0.22, 1, 0.36, 1);
}

.acct-trigger.open .chev {
	transform: rotate(180deg);
}

.acct-panel {
	position: absolute;
	right: 0;
	top: calc(100% + 0.5rem);
	z-index: 60;
	width: 17rem;
	padding: 0.5rem 0 0.25rem;
	border-radius: 1.1rem;
	background: rgba(16, 17, 16, 0.97);
	border: 1px solid rgba(255, 255, 255, 0.1);
	box-shadow: 0 30px 70px rgba(0, 0, 0, 0.7);
}

.acct-label {
	padding: 0.25rem 0.9rem 0.35rem;
	font-size: 0.68rem;
	font-weight: 700;
	letter-spacing: 0.16em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f);
}

.acct-pop-enter-active,
.acct-pop-leave-active {
	transition:
		opacity 0.2s cubic-bezier(0.22, 1, 0.36, 1),
		transform 0.25s cubic-bezier(0.22, 1, 0.36, 1);
}

.acct-pop-enter-from,
.acct-pop-leave-to {
	opacity: 0;
	transform: translateY(-6px);
}
</style>
