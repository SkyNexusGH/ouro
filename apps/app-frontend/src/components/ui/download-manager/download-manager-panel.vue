<script setup lang="ts">
import { DropdownIcon } from '@modrinth/assets'
import {
	Button,
	Collapsible,
	defineMessages,
	injectPageContext,
	useFormatNumber,
	useScrollIndicator,
	useVIntl,
} from '@modrinth/ui'
import { useResizeObserver } from '@vueuse/core'
import { computed, ref, useId, useTemplateRef } from 'vue'

import DownloadManagerJobRow from './download-manager-job.vue'
import type { DownloadManagerJob } from './use-download-manager'

const props = defineProps<{
	activeJobs: DownloadManagerJob[]
	attentionJobs: DownloadManagerJob[]
	completedJobs: DownloadManagerJob[]
	rate: string
}>()
defineEmits<{
	retry: [id: string]
	cancel: [id: string]
	togglePause: [id: string]
	dismiss: [id: string]
	copyDetails: [id: string]
	clearCompleted: []
	open: []
}>()

const { formatMessage } = useVIntl()
const { showAds } = injectPageContext()
const formatNumber = useFormatNumber()
const messages = defineMessages({
	tasks: { id: 'app.download-manager.tasks', defaultMessage: 'Downloads' },
	active: { id: 'app.download-manager.active', defaultMessage: 'Active' },
	attention: { id: 'app.download-manager.attention', defaultMessage: 'Needs attention' },
	clearAll: { id: 'app.download-manager.clear-all', defaultMessage: 'Clear all' },
	clearCompleted: {
		id: 'app.download-manager.clear-completed',
		defaultMessage: 'Clear all completed tasks',
	},
	complete: { id: 'app.download-manager.complete', defaultMessage: 'Complete' },
	empty: { id: 'app.download-manager.no-tasks', defaultMessage: 'No tasks' },
	rate: { id: 'app.download-manager.estimated-rate', defaultMessage: 'Estimated download speed' },
})
const panel = useTemplateRef('panel')
const scrollContainer = useTemplateRef<HTMLElement>('scroll-container')
const scrollContent = useTemplateRef<HTMLElement>('scroll-content')
const { showTopFade, showBottomFade, checkScrollState } = useScrollIndicator(scrollContainer)
useResizeObserver(scrollContent, checkScrollState)
const sectionId = useId()
const collapsed = ref(new Set<string>())
const sections = computed(() =>
	[
		{ id: 'active', label: formatMessage(messages.active), jobs: props.activeJobs },
		{ id: 'attention', label: formatMessage(messages.attention), jobs: props.attentionJobs },
		{ id: 'complete', label: formatMessage(messages.complete), jobs: props.completedJobs },
	].filter((section) => section.jobs.length),
)

function toggleSection(id: string) {
	if (collapsed.value.has(id)) collapsed.value.delete(id)
	else collapsed.value.add(id)
}

defineExpose({ focus: () => panel.value?.focus() })
</script>

<template>
	<div
		ref="panel"
		role="dialog"
		:aria-label="formatMessage(messages.tasks)"
		tabindex="-1"
		class="ouro-downloads flex w-[400px] max-w-[calc(100vw-2rem)] flex-col overflow-hidden outline-none"
	>
		<div class="ouro-downloads__header">
			<div class="flex min-w-0 flex-col gap-1">
				<span class="ouro-eyebrow">{{ formatMessage(messages.tasks) }}</span>
				<span class="text-xl font-semibold leading-6 tracking-tight text-contrast">
					{{
						activeJobs.length
							? `${formatNumber(activeJobs.length)} in progress`
							: 'All caught up'
					}}
				</span>
			</div>
			<span
				v-if="rate"
				v-tooltip="formatMessage(messages.rate)"
				class="ouro-downloads__chip tabular-nums"
			>
				{{ rate }}
			</span>
		</div>
		<div class="relative min-h-0">
			<div
				class="pointer-events-none absolute inset-x-0 top-0 z-10 h-6 bg-gradient-to-b from-[#0b0b0e] to-transparent transition-opacity duration-200 motion-reduce:transition-none"
				:class="showTopFade ? 'opacity-100' : 'opacity-0'"
				aria-hidden="true"
			/>
			<div
				ref="scroll-container"
				class="min-h-0 overflow-y-auto overscroll-contain"
				:style="{
					maxHeight: `min(32rem, max(0px, calc(100dvh - 8rem - ${showAds ? 250 : 0}px)))`,
				}"
			>
				<div ref="scroll-content" class="flex flex-col gap-4 p-2.5">
					<template v-for="(section, index) in sections" :key="section.id">
						<div v-if="index" class="h-px shrink-0 bg-[rgba(255,255,255,0.06)]" />
						<section class="flex flex-col">
							<div
								class="flex items-center gap-2"
								:class="{
									'pt-1.5': index === 0,
									'pb-1.5': index === sections.length - 1,
								}"
							>
								<button
									type="button"
									class="ouro-eyebrow flex min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md border-0 bg-transparent px-1.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand"
									:aria-expanded="!collapsed.has(section.id)"
									:aria-controls="`${sectionId}-${section.id}`"
									@click="toggleSection(section.id)"
								>
									<DropdownIcon
										class="size-4 shrink-0 transition-transform"
										:class="{ '-rotate-90': collapsed.has(section.id) }"
										aria-hidden="true"
									/>
									{{ section.label }}
								</button>
								<Button
									v-if="section.id === 'complete'"
									v-tooltip="formatMessage(messages.clearCompleted)"
									:aria-label="formatMessage(messages.clearCompleted)"
									type="quiet"
									size="xs"
									class="shrink-0"
									:disabled="completedJobs.some((job) => job.busy)"
									@click="$emit('clearCompleted')"
								>
									{{ formatMessage(messages.clearAll) }}
								</Button>
							</div>
							<Collapsible
								:id="`${sectionId}-${section.id}`"
								:collapsed="collapsed.has(section.id)"
							>
								<div
									class="flex flex-col"
									:class="{
										'pt-1.5': index !== sections.length - 1,
										'gap-2': section.id === 'complete',
										'gap-1.5': section.id !== 'complete',
									}"
								>
									<DownloadManagerJobRow
										v-for="job in section.jobs"
										:key="job.id"
										:job="job"
										@retry="$emit('retry', $event)"
										@cancel="$emit('cancel', $event)"
										@toggle-pause="$emit('togglePause', $event)"
										@dismiss="$emit('dismiss', $event)"
										@copy-details="$emit('copyDetails', $event)"
										@open="$emit('open')"
									/>
								</div>
							</Collapsible>
						</section>
					</template>
					<p v-if="!sections.length" class="m-0 p-1.5 text-sm text-primary">
						{{ formatMessage(messages.empty) }}
					</p>
				</div>
			</div>
			<div
				class="pointer-events-none absolute inset-x-0 bottom-0 z-10 h-6 bg-gradient-to-t from-[#0b0b0e] to-transparent transition-opacity duration-200 motion-reduce:transition-none"
				:class="showBottomFade ? 'opacity-100' : 'opacity-0'"
				aria-hidden="true"
			/>
		</div>
	</div>
</template>

<style scoped>
/* Ouro: myhue-style glass panel */
.ouro-downloads {
	border-radius: 24px;
	background: var(--ouro-card-bg, #0b0b0e);
	border: 1px solid var(--ouro-card-border, rgba(255, 255, 255, 0.08));
	box-shadow:
		var(--ouro-card-shadow, none),
		0 30px 60px -20px rgba(0, 0, 0, 0.9);
	backdrop-filter: blur(24px);
	animation: ouro-downloads-in 0.45s cubic-bezier(0.34, 1.56, 0.64, 1) both;
}

.ouro-downloads__header {
	display: flex;
	flex-shrink: 0;
	align-items: center;
	justify-content: space-between;
	gap: 0.75rem;
	padding: 1.1rem 1.25rem 0.9rem;
	border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}

.ouro-downloads__chip {
	padding: 0.3rem 0.7rem;
	border-radius: 999px;
	font-size: 0.8rem;
	font-weight: 600;
	color: var(--color-text-primary, #f7f7f8);
	background: rgba(255, 255, 255, 0.06);
	border: 1px solid rgba(255, 255, 255, 0.08);
}

@keyframes ouro-downloads-in {
	from {
		opacity: 0;
		transform: translateY(-8px) scale(0.97);
	}
	to {
		opacity: 1;
		transform: none;
	}
}

@media (prefers-reduced-motion: reduce) {
	.ouro-downloads {
		animation: none;
	}
}
</style>
