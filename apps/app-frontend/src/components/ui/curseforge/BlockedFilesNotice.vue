<script setup lang="ts">
import { openUrl } from '@tauri-apps/plugin-opener'

import { blockedCurseForgeFiles, clearBlockedCurseForgeFiles } from '@/helpers/curseforge-blocked'
</script>

<template>
	<Transition name="notice-pop">
		<aside v-if="blockedCurseForgeFiles.length > 0" class="blocked-notice" role="alert">
			<div class="flex items-start justify-between gap-4">
				<div>
					<h3 class="m-0 text-base font-semibold text-contrast">
						{{ blockedCurseForgeFiles.length }} file(s) need a manual download
					</h3>
					<p class="m-0 mt-1 text-sm text-secondary">
						These authors don't allow downloads from other launchers. Download each file from
						CurseForge, then drag it onto the instance's Content page.
					</p>
				</div>
				<button class="notice-btn shrink-0" @click="clearBlockedCurseForgeFiles">Dismiss</button>
			</div>
			<ul class="m-0 mt-3 flex max-h-56 list-none flex-col gap-2 overflow-y-auto p-0">
				<li
					v-for="file in blockedCurseForgeFiles"
					:key="`${file.project_id}-${file.file_name}`"
					class="flex items-center justify-between gap-3"
				>
					<span class="min-w-0 truncate text-contrast" :title="file.file_name">
						{{ file.project_name }}
					</span>
					<button class="notice-btn shrink-0" @click="openUrl(file.page_url)">Download page</button>
				</li>
			</ul>
		</aside>
	</Transition>
</template>

<style scoped>
.blocked-notice {
	position: fixed;
	right: 1.25rem;
	bottom: 1.25rem;
	z-index: 50;
	width: min(26rem, calc(100vw - 2.5rem));
	padding: 1rem;
	border-radius: 1rem;
	border: 1px solid var(--color-orange, #ffa347);
	background: var(--color-raised-bg);
	box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
}

.notice-btn {
	border: 1px solid var(--surface-4, #1b1b20);
	border-radius: 999px;
	padding: 0.3rem 0.8rem;
	background: var(--color-button-bg);
	color: var(--color-contrast);
	cursor: pointer;
	font-size: 0.875rem;
}

.notice-pop-enter-active {
	transition:
		transform 0.45s cubic-bezier(0.34, 1.56, 0.64, 1),
		opacity 0.2s ease;
}

.notice-pop-leave-active {
	transition:
		transform 0.2s ease,
		opacity 0.2s ease;
}

.notice-pop-enter-from,
.notice-pop-leave-to {
	transform: translateY(1.5rem) scale(0.96);
	opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
	.notice-pop-enter-active,
	.notice-pop-leave-active {
		transition: opacity 0.2s ease;
	}
	.notice-pop-enter-from,
	.notice-pop-leave-to {
		transform: none;
	}
}
</style>
