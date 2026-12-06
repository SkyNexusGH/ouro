<template>
	<div class="ouro-empty mx-auto flex max-w-full flex-col items-center p-6 text-center">
		<slot name="illustration">
			<div v-if="icon" class="ouro-empty-hex" aria-hidden="true">
				<component :is="icon" />
			</div>
		</slot>
		<div class="flex flex-col items-center gap-1.5">
			<span class="text-2xl font-semibold text-contrast">
				<slot name="heading">{{ heading }}</slot>
			</span>
			<span v-if="$slots.description || description" class="text-secondary">
				<slot name="description">{{ description }}</slot>
			</span>
		</div>
		<div v-if="$slots.actions" class="mt-8 flex flex-wrap justify-center gap-2">
			<slot name="actions" />
		</div>
	</div>
</template>

<script setup lang="ts">
import {
	BoxIcon,
	CheckIcon,
	FileTextIcon,
	ImageIcon,
	ListIcon,
	MapPinIcon,
	MessageIcon,
	SearchIcon,
	UnplugIcon,
	XCircleIcon,
} from '@modrinth/assets'
import type { Component } from 'vue'
import { computed } from 'vue'

// Ouro: a simple icon in a hexagon instead of a big illustration.
const iconMap: Record<string, Component> = {
	done: CheckIcon,
	empty: BoxIcon,
	'empty-inbox': BoxIcon,
	error: XCircleIcon,
	'no-connection': UnplugIcon,
	'no-credit-card': BoxIcon,
	'no-documents': FileTextIcon,
	'no-gps': MapPinIcon,
	'no-images': ImageIcon,
	'no-items-cart': BoxIcon,
	'no-messages': MessageIcon,
	'no-search-result': SearchIcon,
	'no-tasks': ListIcon,
}

const props = defineProps<{
	type?: keyof typeof iconMap
	heading?: string
	description?: string
}>()

const icon = computed(() => (props.type ? iconMap[props.type] : undefined))
</script>

<style scoped>
.ouro-empty-hex {
	display: grid;
	place-items: center;
	width: 5.2rem;
	height: 6rem;
	margin: 1.5rem 0 1.25rem;
	clip-path: polygon(50% 0, 93.3% 25%, 93.3% 75%, 50% 100%, 6.7% 75%, 6.7% 25%);
	background:
		radial-gradient(
			70% 60% at 50% 20%,
			rgba(var(--ouro-accent-rgb, 77, 255, 0), 0.25),
			transparent 70%
		),
		rgba(255, 255, 255, 0.06);
	color: var(--color-brand);
}

.ouro-empty-hex :deep(svg) {
	width: 2rem;
	height: 2rem;
}
</style>
