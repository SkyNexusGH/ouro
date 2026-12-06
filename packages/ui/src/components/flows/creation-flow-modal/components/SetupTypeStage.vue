<template>
	<div class="ouro-setup flex flex-col gap-4" :aria-busy="ctx.navigating.value">
		<span class="ouro-setup-label">
			{{ formatMessage(messages.knownProjectPrompt) }}
		</span>
		<Combobox
			ref="projectSearchCombobox"
			v-model="ctx.projectSearchProjectId.value"
			v-tooltip="ctx.finishDisabled.value ? ctx.finishDisabledTooltip.value : undefined"
			:options="ctx.projectSearchOptions.value"
			searchable
			show-search-icon
			:show-chevron="false"
			:disabled="ctx.finishDisabled.value || ctx.navigating.value"
			:search-placeholder="formatMessage(messages.searchProjectPlaceholder)"
			:no-options-message="
				searchLoading
					? formatMessage(commonMessages.loadingLabel)
					: formatMessage(messages.noResultsFound)
			"
			:disable-search-filter="true"
			@search-input="handleSearch"
		>
			<template #option-suffix="{ item }">
				<div
					class="flex shrink-0 items-center gap-1.5 text-sm font-semibold text-secondary opacity-0 transition-opacity group-hover/option:opacity-100 group-data-[focused=true]/option:opacity-100"
				>
					<span>
						{{
							formatMessage(
								isModpackOption(item.value)
									? messages.installModpack
									: ctx.flowType === 'instance'
										? messages.createInstance
										: commonMessages.continueButton,
							)
						}}
					</span>
					<DownloadIcon v-if="isModpackOption(item.value)" class="size-5 shrink-0" />
					<RightArrowIcon v-else class="size-5 shrink-0" />
				</div>
			</template>
		</Combobox>

		<span class="ouro-setup-label mt-2">
			{{ ctx.flowType === 'instance' ? 'Or start another way' : setupTypeTitle }}
		</span>

		<template v-if="ctx.flowType === 'instance'">
			<div class="ouro-setup-grid">
				<button
					v-for="option in instanceOptions"
					:key="option.id"
					class="ouro-setup-tile"
					:class="{ primary: option.id === 'custom' }"
					:disabled="ctx.navigating.value"
					@click="option.action()"
				>
					<span class="ouro-setup-hex" aria-hidden="true">
						<component :is="option.icon" />
					</span>
					<span class="ouro-setup-title">{{ option.title }}</span>
					<span class="ouro-setup-desc">{{ option.description }}</span>
				</button>
			</div>
		</template>

		<template v-else>
			<div class="flex flex-col gap-3">
				<BigOptionButton
					:disabled="ctx.navigating.value"
					:icon="CompassIcon"
					:title="formatMessage(messages.modpackBaseTitle)"
					:description="formatMessage(messages.modpackBaseDescription)"
					@click="browseModpacks"
				/>
				<BigOptionButton
					:disabled="ctx.navigating.value"
					:icon="UploadIcon"
					:title="formatMessage(messages.uploadModpackTitle)"
					:description="formatMessage(messages.uploadModpackDescription)"
					@click="triggerFileInput"
				/>
				<BigOptionButton
					:disabled="ctx.navigating.value"
					:icon="BoxesIcon"
					:title="formatMessage(messages.customSetupTitle)"
					:description="formatMessage(messages.customSetupDescription)"
					@click="setSetupType('custom')"
				/>
				<BigOptionButton
					v-if="ctx.flowType === 'server-onboarding' || ctx.flowType === 'reset-server'"
					v-tooltip="ctx.finishDisabled.value ? ctx.finishDisabledTooltip.value : undefined"
					:disabled="ctx.navigating.value || ctx.finishDisabled.value"
					:icon="AnvilIcon"
					:title="formatMessage(curseforgeMessages.title)"
					:description="formatMessage(curseforgeMessages.description)"
					@click="ctx.setSetupType('curseforge')"
				/>
				<BigOptionButton
					:disabled="ctx.navigating.value"
					:icon="BoxIcon"
					:title="formatMessage(messages.vanillaMinecraftTitle)"
					:description="formatMessage(messages.vanillaMinecraftDescription)"
					@click="setSetupType('vanilla')"
				/>
			</div>
		</template>
	</div>
</template>

<script setup lang="ts">
import {
	AnvilIcon,
	BoxesIcon,
	BoxIcon,
	BoxImportIcon,
	CompassIcon,
	DownloadIcon,
	RightArrowIcon,
	UploadIcon,
} from '@modrinth/assets'
import { commonMessages, defineMessages, useVIntl } from '@modrinth/ui'
import { computed, h, markRaw, onMounted, ref, watch } from 'vue'

import { useDebugLogger } from '#ui/composables/debug-logger'

import { injectFilePicker } from '../../../../providers'
import BigOptionButton from '../../../base/BigOptionButton.vue'
import Combobox from '../../../base/Combobox.vue'
import { injectCreationFlowContext } from '../creation-flow-context'
import { curseforgeMessages } from '../curseforge'

const debug = useDebugLogger('SetupTypeStage')
const ctx = injectCreationFlowContext()
const filePicker = injectFilePicker()
const { setSetupType: _setSetupType } = ctx
const { formatMessage } = useVIntl()

const searchLoading = ref(false)
const projectSearchCombobox = ref<{ $el: HTMLElement }>()

const messages = defineMessages({
	knownProjectPrompt: {
		id: 'creation-flow.modal.project.known-project.prompt',
		defaultMessage: 'Already know what you want to play?',
	},
	searchProjectPlaceholder: {
		id: 'creation-flow.modal.project.search.placeholder',
		defaultMessage: 'Search mods, modpacks, and more...',
	},
	noResultsFound: {
		id: 'creation-flow.modal.project.search.no-results',
		defaultMessage: 'No results found',
	},
	installModpack: {
		id: 'creation-flow.modal.project.search.install-modpack',
		defaultMessage: 'Install modpack',
	},
	createInstance: {
		id: 'creation-flow.modal.project.search.create-instance',
		defaultMessage: 'Create instance',
	},
	instanceTypeTitle: {
		id: 'creation-flow.modal.setup-type.title.instance',
		defaultMessage: 'Choose instance type',
	},
	installationTypeTitle: {
		id: 'creation-flow.modal.setup-type.title.installation',
		defaultMessage: 'Select installation type',
	},
	worldTypeTitle: {
		id: 'creation-flow.modal.setup-type.title.world',
		defaultMessage: 'Select world type',
	},
	customSetupTitle: {
		id: 'creation-flow.modal.setup-type.option.custom-setup.title',
		defaultMessage: 'Custom setup',
	},
	customSetupDescription: {
		id: 'creation-flow.modal.setup-type.option.custom-setup.description',
		defaultMessage: 'Start from scratch by picking a loader and game version.',
	},
	modpackBaseTitle: {
		id: 'creation-flow.modal.setup-type.option.modpack-base.title',
		defaultMessage: 'Start from a mod or modpack',
	},
	modpackBaseDescription: {
		id: 'creation-flow.modal.setup-type.option.modpack-base.description',
		defaultMessage: 'Choose a project and we’ll use its latest version.',
	},
	uploadModpackTitle: {
		id: 'creation-flow.modal.setup-type.option.upload-modpack.title',
		defaultMessage: 'Upload a modpack',
	},
	uploadModpackDescription: {
		id: 'creation-flow.modal.setup-type.option.upload-modpack.description',
		defaultMessage: 'Install a modpack from an .mrpack file on your device.',
	},
	importInstanceTitle: {
		id: 'creation-flow.modal.setup-type.option.import-instance.title',
		defaultMessage: 'Import instance',
	},
	importInstanceDescription: {
		id: 'creation-flow.modal.setup-type.option.import-instance.description',
		defaultMessage: 'Import an instance from Prism, CurseForge, or similar.',
	},
	vanillaMinecraftTitle: {
		id: 'creation-flow.modal.setup-type.option.vanilla-minecraft.title',
		defaultMessage: 'Vanilla Minecraft',
	},
	vanillaMinecraftDescription: {
		id: 'creation-flow.modal.setup-type.option.vanilla-minecraft.description',
		defaultMessage: 'Classic Minecraft with no mods or plugins.',
	},
})

const instanceOptions = computed(() => [
	{
		id: 'custom',
		icon: BoxesIcon,
		title: formatMessage(messages.customSetupTitle),
		description: formatMessage(messages.customSetupDescription),
		action: () => setSetupType('custom'),
	},
	{
		id: 'modpack',
		icon: CompassIcon,
		title: formatMessage(messages.modpackBaseTitle),
		description: formatMessage(messages.modpackBaseDescription),
		action: () => browseModpacks(),
	},
	{
		id: 'upload',
		icon: UploadIcon,
		title: formatMessage(messages.uploadModpackTitle),
		description: formatMessage(messages.uploadModpackDescription),
		action: () => void triggerFileInput(),
	},
	{
		id: 'import',
		icon: BoxImportIcon,
		title: formatMessage(messages.importInstanceTitle),
		description: formatMessage(messages.importInstanceDescription),
		action: () => ctx.setImportMode(),
	},
])

const setupTypeTitle = computed(() => {
	if (ctx.flowType === 'instance') {
		return formatMessage(messages.instanceTypeTitle)
	}
	if (ctx.flowType === 'server-onboarding' || ctx.flowType === 'reset-server') {
		return formatMessage(messages.installationTypeTitle)
	}
	return formatMessage(messages.worldTypeTitle)
})

function isModpackOption(projectId: string) {
	return ctx.projectSearchHits.value[projectId]?.projectType === 'modpack'
}

function setSetupType(type: 'custom' | 'vanilla') {
	debug('selected:', type)
	_setSetupType(type)
}

function selectModpack() {
	debug('selected: modpack')
	_setSetupType('modpack')
}

function proceedWithModpack() {
	if (ctx.finishDisabled.value) return

	if (ctx.flowType === 'instance') {
		ctx.finish()
	} else {
		ctx.modal.value?.setStage('final-config')
	}
}

function browseModpacks() {
	if (ctx.finishDisabled.value) return

	selectModpack()
	ctx.browseModpacks()
}

async function triggerFileInput() {
	if (ctx.finishDisabled.value) return

	const picked = await filePicker.pickModpackFile({
		readFile: ctx.flowType !== 'instance',
	})
	if (!picked) return

	selectModpack()
	ctx.modpackFile.value = picked.file ?? null
	ctx.modpackFilePath.value = picked.path ?? null
	proceedWithModpack()
}

async function search(query: string) {
	try {
		if (!query.trim()) {
			ctx.projectSearchOptions.value = []
			return
		}
		const results = await ctx.searchProjects(query.trim(), 10)

		ctx.projectSearchHits.value = {}
		for (const hit of results.hits) {
			ctx.projectSearchHits.value[hit.project_id] = {
				title: hit.title,
				iconUrl: hit.icon_url,
				latestVersion: hit.latest_version,
				projectType: hit.project_type ?? 'modpack',
			}
		}

		ctx.projectSearchOptions.value = results.hits.map((hit) => ({
			label: hit.title,
			value: hit.project_id,
			icon: markRaw({
				setup: () => () =>
					h('img', {
						src: hit.icon_url,
						alt: hit.title,
						class: 'h-5 w-5 rounded',
					}),
			}),
		}))
	} catch (error) {
		debug('project search failed:', error)
		ctx.projectSearchOptions.value = []
	} finally {
		searchLoading.value = false
	}
}

async function handleSearch(query: string) {
	searchLoading.value = true
	await search(query)
}

onMounted(() => {
	ctx.projectSearchProjectId.value = undefined
	search('')
	setTimeout(() => {
		projectSearchCombobox.value?.$el.querySelector('input')?.focus()
	}, 150)
})

watch(
	() => ctx.projectSearchProjectId.value,
	async (projectId, oldProjectId) => {
		if (projectId === oldProjectId) return

		if (!projectId) return
		const hit = ctx.projectSearchHits.value[projectId]

		if (ctx.flowType === 'instance' || hit?.projectType !== 'modpack') {
			void ctx.selectProject(projectId, hit?.projectType ?? 'mod')
			return
		}

		try {
			const versions = await ctx.getProjectVersions(projectId)
			if (ctx.projectSearchProjectId.value !== projectId || versions.length === 0) return

			selectModpack()
			ctx.modpackSelection.value = {
				projectId,
				versionId: versions[0].id,
				name: hit?.title ?? '',
				iconUrl: hit?.iconUrl,
			}
			proceedWithModpack()
		} catch (error) {
			debug('failed to load project versions:', error)
		}
	},
)
</script>

<style scoped>
.ouro-setup-label {
	font-size: 0.7rem;
	font-weight: 700;
	letter-spacing: 0.16em;
	text-transform: uppercase;
	color: var(--color-text-tertiary, #85858f);
}

.ouro-setup :deep(.combobox-trigger),
.ouro-setup :deep(input) {
	border-radius: 999px;
}

.ouro-setup-grid {
	display: grid;
	grid-template-columns: repeat(2, minmax(0, 1fr));
	gap: 0.75rem;
}

.ouro-setup-tile {
	display: flex;
	flex-direction: column;
	align-items: flex-start;
	gap: 0.35rem;
	min-height: 9.5rem;
	padding: 1.1rem;
	border-radius: 22px;
	border: 1px solid rgba(255, 255, 255, 0.07);
	background: linear-gradient(180deg, rgba(255, 255, 255, 0.04), rgba(255, 255, 255, 0.015));
	text-align: left;
	cursor: pointer;
	transition:
		border-color 0.25s cubic-bezier(0.22, 1, 0.36, 1),
		background 0.25s cubic-bezier(0.22, 1, 0.36, 1);
}

.ouro-setup-tile:hover:not(:disabled) {
	border-color: rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.45);
	background:
		radial-gradient(
			90% 80% at 0% 0%,
			rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.1),
			transparent 70%
		),
		rgba(255, 255, 255, 0.03);
}

.ouro-setup-tile:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.ouro-setup-tile:disabled {
	opacity: 0.5;
	cursor: default;
}

.ouro-setup-hex {
	display: grid;
	place-items: center;
	width: 2.6rem;
	height: 2.9rem;
	margin-bottom: 0.4rem;
	clip-path: polygon(50% 0, 93.3% 25%, 93.3% 75%, 50% 100%, 6.7% 75%, 6.7% 25%);
	background: rgba(255, 255, 255, 0.08);
	color: var(--color-contrast);
}

.ouro-setup-tile.primary .ouro-setup-hex {
	background: linear-gradient(160deg, var(--ouro-lime, #4dff00), var(--ouro-lime-pale, #d8ffa8));
	color: #000;
}

.ouro-setup-hex :deep(svg) {
	width: 1.2rem;
	height: 1.2rem;
}

.ouro-setup-title {
	font-weight: 700;
	color: var(--color-contrast);
}

.ouro-setup-desc {
	font-size: 0.82rem;
	line-height: 1.4;
	color: var(--color-secondary);
}

@media (prefers-reduced-motion: reduce) {
	.ouro-setup-tile {
		transition: none;
	}
}
</style>
