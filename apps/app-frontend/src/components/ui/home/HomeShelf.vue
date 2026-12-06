<script setup lang="ts">
import { ChevronLeftIcon, ChevronRightIcon } from '@modrinth/assets'
import { ref } from 'vue'

defineProps<{ title: string }>()

const row = ref<HTMLElement | null>(null)

function scrollBy(direction: 1 | -1) {
	const el = row.value
	if (!el) return
	el.scrollBy({ left: direction * el.clientWidth * 0.8, behavior: 'smooth' })
}

// Let a normal mouse wheel scroll the row sideways.
function onWheel(event: WheelEvent) {
	const el = row.value
	if (!el || Math.abs(event.deltaX) > Math.abs(event.deltaY)) return
	if (el.scrollWidth <= el.clientWidth) return
	const atStart = el.scrollLeft <= 0 && event.deltaY < 0
	const atEnd = el.scrollLeft + el.clientWidth >= el.scrollWidth - 1 && event.deltaY > 0
	if (atStart || atEnd) return
	event.preventDefault()
	el.scrollLeft += event.deltaY
}
</script>

<template>
	<section class="shelf">
		<header>
			<h2>{{ title }}</h2>
			<slot name="extra" />
			<div class="arrows">
				<button aria-label="Scroll left" @click="scrollBy(-1)"><ChevronLeftIcon /></button>
				<button aria-label="Scroll right" @click="scrollBy(1)"><ChevronRightIcon /></button>
			</div>
		</header>
		<div ref="row" class="row" @wheel="onWheel">
			<slot />
		</div>
	</section>
</template>

<style scoped>
.shelf {
	padding: 0.25rem 3.5rem 0.75rem;
}

header {
	display: flex;
	align-items: center;
	gap: 0.75rem;
	margin-bottom: 0.75rem;
}

h2 {
	margin: 0;
	font-size: 1rem;
	font-weight: 700;
	color: var(--color-contrast);
}

.arrows {
	margin-left: auto;
	display: flex;
	gap: 0.3rem;
}

.arrows button {
	display: grid;
	place-items: center;
	width: 1.9rem;
	height: 1.9rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.1);
	background: rgba(255, 255, 255, 0.04);
	color: var(--color-secondary);
	cursor: pointer;
	transition: background 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}

.arrows button:hover {
	background: rgba(255, 255, 255, 0.1);
	color: var(--color-contrast);
}

.arrows svg {
	width: 1rem;
	height: 1rem;
}

.row {
	display: flex;
	gap: 0.9rem;
	overflow-x: auto;
	padding: 0.4rem 0.2rem 0.6rem;
	margin: -0.4rem -0.2rem 0;
	scrollbar-width: none;
	/* fade the last tile out instead of chopping it at the edge */
	mask-image: linear-gradient(90deg, #000 calc(100% - 5rem), transparent);
}

.row::-webkit-scrollbar {
	display: none;
}
</style>
