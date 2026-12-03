<script setup lang="ts">
import {
	CompassIcon,
	HomeIcon,
	ImageIcon,
	SettingsIcon,
	ShirtIcon,
} from '@modrinth/assets'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'



const props = defineProps<{
	showSkins?: boolean
	showScreenshots?: boolean
	offline?: boolean
}>()

const emit = defineEmits<{
	newInstance: []
	openSettings: []
}>()

const route = useRoute()
const router = useRouter()

type DockLink = {
	id: string
	label: string
	icon: unknown
	to: string
	isActive: () => boolean
}

const links = computed<DockLink[]>(() => {
	const list: DockLink[] = [
		{
			id: 'home',
			label: 'Home',
			icon: HomeIcon,
			to: '/',
			isActive: () => route.path === '/' || route.path.startsWith('/instance'),
		},
		{
			id: 'browse',
			label: 'Browse',
			icon: CompassIcon,
			to: '/browse/modpack',
			isActive: () => route.path.startsWith('/browse') || route.path.startsWith('/project'),
		},
	]
	if (props.showSkins !== false) {
		list.push({
			id: 'skins',
			label: 'Skins',
			icon: ShirtIcon,
			to: '/skins',
			isActive: () => route.path.startsWith('/skins'),
		})
	}
	if (props.showScreenshots) {
		list.push({
			id: 'screenshots',
			label: 'Screenshots',
			icon: ImageIcon,
			to: '/screenshots',
			isActive: () => route.path.startsWith('/screenshots'),
		})
	}
	return list
})


// ---------- springy indicator dot ----------
const dockEl = ref<HTMLElement | null>(null)
const dotX = ref<number | null>(null)

function updateDot() {
	const active = dockEl.value?.querySelector<HTMLElement>('.dock-item[data-active="true"]')
	dotX.value = active ? active.offsetLeft + active.offsetWidth / 2 - 3 : null
}

function bump(el: HTMLElement | null) {
	if (!el) return
	el.classList.remove('bump')
	void el.offsetWidth
	el.classList.add('bump')
}

async function go(link: DockLink, event: MouseEvent) {
	bump(event.currentTarget as HTMLElement)
	if (!link.isActive() || route.path !== link.to) await router.push(link.to)
}

watch(
	() => route.fullPath,
	() => nextTick(updateDot),
)
watch(links, () => nextTick(updateDot))
let resizeObserver: ResizeObserver | null = null
onMounted(() => {
	nextTick(updateDot)
	if (dockEl.value) {
		resizeObserver = new ResizeObserver(updateDot)
		resizeObserver.observe(dockEl.value)
	}
})
onBeforeUnmount(() => resizeObserver?.disconnect())
</script>

<template>
	<div class="dock-wrap">
		<nav ref="dockEl" class="dock" aria-label="Main navigation">
			<span
				v-if="dotX !== null"
				class="dock-dot"
				aria-hidden="true"
				:style="{ transform: `translateX(${dotX}px)` }"
			/>
			<button
				v-for="link in links"
				:key="link.id"
				class="dock-item"
				:data-active="link.isActive()"
				:aria-current="link.isActive() ? 'page' : undefined"
				:aria-label="link.label"
				@click="go(link, $event)"
			>
				<component :is="link.icon" aria-hidden="true" />
				<span class="tip">{{ link.label }}</span>
			</button>




			<span class="dock-sep" aria-hidden="true" />

			<button
				class="dock-item"
				aria-label="Settings"
				@click="
					(e) => {
						bump(e.currentTarget as HTMLElement)
						emit('openSettings')
					}
				"
			>
				<SettingsIcon aria-hidden="true" />
				<span class="tip">Settings</span>
			</button>
		</nav>
	</div>
</template>

<style scoped>
/* .dock-item rules use :deep so they also style DockPlayButton's internals. */
.dock-wrap {
	position: fixed;
	left: 50%;
	bottom: 18px;
	z-index: 40;
	transform: translateX(-50%);
	animation: dock-rise 0.9s cubic-bezier(0.34, 1.56, 0.64, 1) 0.1s both;
}

@keyframes dock-rise {
	from {
		transform: translate(-50%, 140%);
	}
	to {
		transform: translate(-50%, 0);
	}
}

.dock {
	position: relative;
	display: flex;
	align-items: center;
	gap: 6px;
	padding: 9px 11px;
	border-radius: 26px;
	background: rgba(11, 11, 14, 0.72);
	border: 1px solid rgba(255, 255, 255, 0.08);
	backdrop-filter: blur(18px) saturate(1.3);
	box-shadow:
		0 20px 50px -10px rgba(0, 0, 0, 0.85),
		inset 0 1px 0 rgba(255, 255, 255, 0.05);
}

.dock-sep {
	width: 1px;
	align-self: stretch;
	margin: 6px 3px;
	background: rgba(255, 255, 255, 0.1);
}

.dock-item {
	position: relative;
	display: grid;
	place-items: center;
	width: 50px;
	height: 50px;
	border: none;
	border-radius: 16px;
	background: transparent;
	color: var(--color-secondary, #b9c2b4);
	cursor: pointer;
	transform-origin: 50% 100%;
	transition:
		transform 0.45s cubic-bezier(0.18, 1.9, 0.5, 1),
		background 0.2s,
		color 0.2s;
}

:deep(.dock-item > svg) {
	width: 24px;
	height: 24px;
}

.dock-item:hover:not(:disabled) {
	background: rgba(255, 255, 255, 0.07);
	color: var(--color-contrast);
	transform: translateY(-3px) scale(1.08);
}

.dock-item:focus-visible {
	outline: 2px solid var(--color-brand);
	outline-offset: 2px;
}

.dock-item:disabled {
	opacity: 0.45;
	cursor: not-allowed;
}

.dock-item[data-active='true'] {
	color: var(--color-text-primary, #f7f7f8);
	background: rgba(255, 255, 255, 0.07);
}

.dock-item.bump {
	animation: bump 0.6s cubic-bezier(0.18, 1.9, 0.5, 1);
}

@keyframes bump {
	0% {
		transform: scale(1);
	}
	35% {
		transform: scale(0.8) translateY(3px);
	}
	70% {
		transform: scale(1.22) translateY(-7px);
	}
	100% {
		transform: scale(1);
	}
}

:deep(.tip) {
	position: absolute;
	bottom: calc(100% + 14px);
	left: 50%;
	padding: 0.3rem 0.65rem;
	border-radius: 10px;
	background: #0e0e12;
	border: 1px solid rgba(255, 255, 255, 0.1);
	color: var(--color-contrast);
	font-size: 0.8rem;
	font-weight: 600;
	white-space: nowrap;
	opacity: 0;
	pointer-events: none;
	transform: translate(-50%, 6px) scale(0.8);
	transition:
		opacity 0.15s,
		transform 0.35s cubic-bezier(0.34, 1.56, 0.64, 1);
}

:deep(.dock-item:hover .tip),
:deep(.dock-item:focus-visible .tip) {
	opacity: 1;
	transform: translate(-50%, 0) scale(1);
}

.dock-dot {
	position: absolute;
	bottom: 3px;
	left: 0;
	width: 6px;
	height: 6px;
	border-radius: 50%;
	background: var(--color-brand);
	box-shadow: 0 0 8px 1px rgba(77, 255, 0, 0.55);
	transition: transform 0.6s cubic-bezier(0.18, 1.9, 0.5, 1);
}

@media (prefers-reduced-motion: reduce) {
	.dock-wrap,
	.dock-item.bump {
		animation: none;
	}
	.dock-item,
	.dock-dot,
	:deep(.tip) {
		transition: none;
	}
}
</style>
