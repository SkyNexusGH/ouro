<script setup lang="ts">
import { CheckIcon, SpinnerIcon } from '@modrinth/assets'
import { injectInstanceImport, injectNotificationManager } from '@modrinth/ui'
import { computed, onMounted, ref } from 'vue'

import ouroLogoUrl from '@/assets/branding/ouro-logo.png'
import ThemeGallery from '@/components/ui/theme/ThemeGallery.vue'
import { handleSevereError } from '@/composables/use-error.js'
import { login, set_default_user } from '@/helpers/auth.js'

const emit = defineEmits<{ done: [] }>()

const { handleError, addNotification } = injectNotificationManager()
const importProvider = injectInstanceImport()

const STEPS = ['welcome', 'signin', 'theme', 'import'] as const
type Step = (typeof STEPS)[number]
const step = ref<Step>('welcome')
const stepIndex = computed(() => STEPS.indexOf(step.value))

function next() {
	const i = stepIndex.value
	if (i < STEPS.length - 1) step.value = STEPS[i + 1]
	else finish()
}

function back() {
	const i = stepIndex.value
	if (i > 0) step.value = STEPS[i - 1]
}

function finish() {
	emit('done')
}

// ---------- sign in ----------
const signingIn = ref(false)
const signedInName = ref<string | null>(null)

async function signIn() {
	signingIn.value = true
	try {
		const credential = (await login().catch(handleSevereError)) as
			| { profile?: { id: string; name: string } }
			| undefined
		if (credential?.profile) {
			await set_default_user(credential.profile.id).catch(handleError)
			signedInName.value = credential.profile.name
		}
	} finally {
		signingIn.value = false
	}
}

// ---------- import ----------
type Launcher = { name: string; path: string; instances: string[] }
const launchers = ref<Launcher[] | null>(null)
const selected = ref<Set<string>>(new Set())
const importing = ref(false)
const imported = ref(false)

const launcherLabels: Record<string, string> = {
	MultiMC: 'MultiMC',
	GDLauncher: 'GDLauncher',
	ATLauncher: 'ATLauncher',
	Curseforge: 'CurseForge',
	PrismLauncher: 'Prism Launcher',
}

const key = (launcher: string, instance: string) => `${launcher}\u0000${instance}`

function toggle(launcher: string, instance: string) {
	const k = key(launcher, instance)
	const nextSet = new Set(selected.value)
	if (nextSet.has(k)) nextSet.delete(k)
	else nextSet.add(k)
	selected.value = nextSet
}

async function detect() {
	try {
		launchers.value = await importProvider.getDetectedLaunchers()
	} catch (error) {
		handleError(error as Error)
		launchers.value = []
	}
}

async function runImport() {
	if (!launchers.value || selected.value.size === 0) return
	importing.value = true
	try {
		const selections = launchers.value
			.map((l) => ({
				launcher: l.name,
				path: l.path,
				instanceNames: l.instances.filter((i) => selected.value.has(key(l.name, i))),
			}))
			.filter((s) => s.instanceNames.length > 0)
		await importProvider.importInstances(selections)
		imported.value = true
		addNotification({
			type: 'success',
			title: 'Import started',
			text: `Bringing over ${selected.value.size} instance(s). You can follow the progress in Downloads.`,
		})
	} catch (error) {
		handleError(error as Error)
	} finally {
		importing.value = false
	}
}

onMounted(() => {
	void detect()
})
</script>

<template>
	<div class="first-run" role="dialog" aria-modal="true" aria-label="Welcome to Ouro">
		<div class="first-run__glow" aria-hidden="true" />

		<Transition name="step" mode="out-in">
			<!-- 1. Welcome -->
			<section v-if="step === 'welcome'" key="welcome" class="step step--center">
				<img :src="ouroLogoUrl" alt="" class="welcome-logo" />
				<h1 class="welcome-title">Welcome to <span class="wordmark">Ouro</span></h1>
				<p class="lead">
					A free, open-source Minecraft launcher. No ads, no tracking. Let’s get you set up; it
					only takes a minute.
				</p>
				<button class="primary" @click="next">Get started</button>
			</section>

			<!-- 2. Sign in -->
			<section v-else-if="step === 'signin'" key="signin" class="step step--center">
				<p class="ouro-eyebrow">Step 1 of 3</p>
				<h2 class="title">Sign in to Minecraft</h2>
				<p class="lead">
					Use the Microsoft account that owns Minecraft: Java Edition. Ouro never sees your
					password; you sign in on Microsoft’s own page.
				</p>
				<div v-if="signedInName" class="signed-in">
					<CheckIcon aria-hidden="true" />
					Signed in as <strong>{{ signedInName }}</strong>
				</div>
				<button v-else class="primary" :disabled="signingIn" @click="signIn">
					<SpinnerIcon v-if="signingIn" class="animate-spin" aria-hidden="true" />
					{{ signingIn ? 'Waiting for Microsoft…' : 'Sign in with Microsoft' }}
				</button>
			</section>

			<!-- 3. Theme -->
			<section v-else-if="step === 'theme'" key="theme" class="step step--wide">
				<div class="text-center">
					<p class="ouro-eyebrow">Step 2 of 3</p>
					<h2 class="title">Make it yours</h2>
					<p class="lead">Pick a theme. You can change it any time in Settings → Appearance.</p>
				</div>
				<div class="gallery-wrap">
					<ThemeGallery :show-background="false" />
				</div>
			</section>

			<!-- 4. Import -->
			<section v-else key="import" class="step step--wide">
				<div class="text-center">
					<p class="ouro-eyebrow">Step 3 of 3</p>
					<h2 class="title">Bring your instances</h2>
					<p class="lead">Copy instances over from other launchers. The originals stay untouched.</p>
				</div>

				<div v-if="launchers === null" class="import-status">
					<SpinnerIcon class="animate-spin" aria-hidden="true" /> Looking for other launchers…
				</div>
				<div v-else-if="launchers.length === 0" class="import-status">
					No other launchers found on this PC. You can always import later from the New instance
					window.
				</div>
				<div v-else class="import-list">
					<div v-for="launcher in launchers" :key="launcher.name" class="import-group">
						<p class="ouro-eyebrow">{{ launcherLabels[launcher.name] ?? launcher.name }}</p>
						<label
							v-for="instance in launcher.instances"
							:key="instance"
							class="import-row"
							:class="{ checked: selected.has(key(launcher.name, instance)) }"
						>
							<input
								type="checkbox"
								:checked="selected.has(key(launcher.name, instance))"
								:disabled="imported"
								@change="toggle(launcher.name, instance)"
							/>
							<span class="truncate">{{ instance }}</span>
						</label>
					</div>
				</div>
				<p class="note">Importing from the Modrinth App is coming in a later update.</p>
				<button
					v-if="launchers?.length && !imported"
					class="primary self-center"
					:disabled="importing || selected.size === 0"
					@click="runImport"
				>
					<SpinnerIcon v-if="importing" class="animate-spin" aria-hidden="true" />
					{{ selected.size ? `Import ${selected.size} instance(s)` : 'Select instances to import' }}
				</button>
			</section>
		</Transition>

		<footer class="first-run__footer">
			<button v-if="stepIndex > 0" class="ghost" @click="back">Back</button>
			<span v-else />
			<div class="dots" aria-hidden="true">
				<span v-for="(s, i) in STEPS" :key="s" class="dot" :class="{ active: i === stepIndex }" />
			</div>
			<button v-if="stepIndex > 0 && stepIndex < STEPS.length - 1" class="ghost" @click="next">
				{{ step === 'signin' && !signedInName ? 'Skip for now' : 'Next' }}
			</button>
			<button v-else-if="stepIndex === STEPS.length - 1" class="ghost strong" @click="finish">
				{{ imported ? 'Done' : 'Skip and finish' }}
			</button>
			<button v-else class="ghost" @click="finish">Skip setup</button>
		</footer>
	</div>
</template>

<style scoped>
.first-run {
	position: fixed;
	inset: 0;
	z-index: 300;
	display: flex;
	flex-direction: column;
	align-items: center;
	justify-content: center;
	padding: 2rem 2rem 6rem;
	background: #040405;
	color: var(--color-text-primary, #f7f7f8);
	overflow-y: auto;
}

.first-run__glow {
	position: absolute;
	inset: 0;
	pointer-events: none;
	background:
		radial-gradient(50% 40% at 50% 30%, rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.12), transparent 70%),
		radial-gradient(40% 40% at 80% 90%, rgba(255, 255, 255, 0.04), transparent 70%);
}

.step {
	position: relative;
	display: flex;
	flex-direction: column;
	gap: 1rem;
	width: 100%;
}

.step--center {
	max-width: 520px;
	align-items: center;
	text-align: center;
}

.step--wide {
	max-width: 880px;
}

.welcome-logo {
	width: 120px;
	height: 120px;
	animation: logo-in 1.1s cubic-bezier(0.22, 1, 0.36, 1) both;
}

@keyframes logo-in {
	0% {
		opacity: 0;
		transform: scale(0.6);
	}
	100% {
		opacity: 1;
		transform: scale(1);
	}
}

.welcome-title {
	margin: 0.5rem 0 0;
	font-size: clamp(2.4rem, 6vw, 3.6rem);
	font-weight: 600;
	letter-spacing: -0.04em;
	animation: rise 0.8s cubic-bezier(0.22, 1, 0.36, 1) 0.35s both;
}

.wordmark {
	background: var(--ouro-gradient, linear-gradient(90deg, #4dff00, #d8ffa8));
	-webkit-background-clip: text;
	background-clip: text;
	color: transparent;
}

.title {
	margin: 0;
	font-size: 2rem;
	font-weight: 600;
	letter-spacing: -0.03em;
}

.lead {
	margin: 0;
	color: var(--color-text-tertiary, #85858f);
	font-size: 1.05rem;
	line-height: 1.5;
	animation: rise 0.8s cubic-bezier(0.22, 1, 0.36, 1) 0.45s both;
}

@keyframes rise {
	from {
		opacity: 0;
		transform: translateY(14px);
	}
	to {
		opacity: 1;
		transform: none;
	}
}

.primary {
	display: inline-flex;
	align-items: center;
	gap: 0.6rem;
	margin-top: 0.75rem;
	padding: 0.85rem 1.8rem;
	border: none;
	border-radius: 999px;
	background: #f7f7f8;
	color: #000;
	font: inherit;
	font-size: 1.05rem;
	font-weight: 600;
	cursor: pointer;
	transition: transform 0.45s cubic-bezier(0.22, 1, 0.36, 1);
}

.primary:hover:not(:disabled) {
	transform: translateY(-2px) scale(1.04);
}

.primary:active:not(:disabled) {
	transform: scale(0.94);
}

.primary:disabled {
	opacity: 0.55;
	cursor: not-allowed;
}

.primary:focus-visible,
.ghost:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 3px;
}

.primary :deep(svg),
.signed-in :deep(svg) {
	width: 18px;
	height: 18px;
}

.signed-in {
	display: inline-flex;
	align-items: center;
	gap: 0.5rem;
	margin-top: 0.75rem;
	padding: 0.7rem 1.2rem;
	border-radius: 999px;
	background: rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.12);
	border: 1px solid rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.35);
}

.signed-in :deep(svg) {
	color: var(--color-brand);
}

.gallery-wrap {
	margin-top: 1rem;
}

.import-status,
.note {
	margin: 0.5rem 0 0;
	color: var(--color-text-tertiary, #85858f);
	text-align: center;
}

.import-status {
	display: flex;
	align-items: center;
	justify-content: center;
	gap: 0.5rem;
	padding: 2rem;
	border-radius: 20px;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
}

.import-list {
	display: flex;
	flex-direction: column;
	gap: 1.25rem;
	max-height: 46vh;
	overflow-y: auto;
	padding: 1.25rem;
	border-radius: 24px;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
	box-shadow: var(--ouro-card-shadow);
}

.import-group {
	display: flex;
	flex-direction: column;
	gap: 0.4rem;
}

.import-row {
	display: flex;
	align-items: center;
	gap: 0.7rem;
	padding: 0.6rem 0.8rem;
	border-radius: 12px;
	cursor: pointer;
	border: 1px solid transparent;
}

.import-row:hover {
	background: rgba(255, 255, 255, 0.04);
}

.import-row.checked {
	background: rgba(255, 255, 255, 0.06);
	border-color: rgba(255, 255, 255, 0.1);
}

.import-row input {
	accent-color: var(--color-brand);
	width: 16px;
	height: 16px;
}

.first-run__footer {
	position: fixed;
	left: 0;
	right: 0;
	bottom: 0;
	display: flex;
	align-items: center;
	justify-content: space-between;
	padding: 1.25rem 2rem;
}

.ghost {
	padding: 0.6rem 1.2rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.12);
	background: rgba(255, 255, 255, 0.04);
	color: var(--color-text-primary, #f7f7f8);
	font: inherit;
	font-weight: 600;
	cursor: pointer;
}

.ghost.strong {
	background: #f7f7f8;
	color: #000;
	border-color: transparent;
}

.dots {
	display: flex;
	gap: 0.5rem;
}

.dot {
	width: 8px;
	height: 8px;
	border-radius: 999px;
	background: rgba(255, 255, 255, 0.18);
	transition:
		width 0.45s cubic-bezier(0.22, 1, 0.36, 1),
		background 0.2s;
}

.dot.active {
	width: 24px;
	background: var(--color-brand);
}

.step-enter-active {
	transition:
		opacity 0.35s ease,
		transform 0.55s cubic-bezier(0.22, 1, 0.36, 1);
}

.step-leave-active {
	transition:
		opacity 0.2s ease,
		transform 0.2s ease;
}

.step-enter-from {
	opacity: 0;
	transform: translateX(40px);
}

.step-leave-to {
	opacity: 0;
	transform: translateX(-30px);
}

@media (prefers-reduced-motion: reduce) {
	.welcome-logo,
	.welcome-title,
	.lead {
		animation: none;
	}
	.step-enter-active,
	.step-leave-active {
		transition: opacity 0.2s ease;
	}
	.step-enter-from,
	.step-leave-to {
		transform: none;
	}
}
</style>
