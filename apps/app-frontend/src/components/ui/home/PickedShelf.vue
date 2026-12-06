<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { useRouter } from 'vue-router'

import { get_search_results } from '@/helpers/cache.js'
import type { GameInstance } from '@/helpers/types'

import HomeShelf from './HomeShelf.vue'
import HomeTile from './HomeTile.vue'

type SearchHit = {
	project_id: string
	slug?: string
	title: string
	author: string
	icon_url?: string | null
	featured_gallery?: string | null
	gallery?: string[]
	downloads: number
}

const props = defineProps<{ instance: GameInstance }>()
const router = useRouter()

// Popular things that work with the selected instance: mods for modded, resource packs for vanilla.
const kind = computed(() => (props.instance.loader === 'vanilla' ? 'resourcepack' : 'mod'))

const searchKey = computed(() => {
	const facets: string[][] = [
		[`project_type:${kind.value}`],
		[`versions:${props.instance.game_version}`],
	]
	if (kind.value === 'mod') facets.push([`categories:${props.instance.loader}`])
	return `?facets=${encodeURIComponent(JSON.stringify(facets))}&index=downloads&limit=12`
})

const { data } = useQuery({
	queryKey: computed(() => ['ouro-picked', searchKey.value]),
	queryFn: async () => {
		const res = (await get_search_results(
			searchKey.value,
			'stale_while_revalidate_skip_offline',
		)) as {
			result?: { hits?: SearchHit[] }
		} | null
		return res?.result?.hits ?? []
	},
	staleTime: 10 * 60_000,
})

const hits = computed(() => data.value ?? [])

const title = computed(() => {
	const loader = props.instance.loader
	const name =
		loader === 'neoforge'
			? 'NeoForge'
			: loader === 'vanilla'
				? 'Vanilla'
				: loader.charAt(0).toUpperCase() + loader.slice(1)
	return `Picked for ${name} ${props.instance.game_version}`
})

function formatDownloads(n: number) {
	if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(n >= 10_000_000 ? 0 : 1)}M downloads`
	if (n >= 1_000) return `${Math.round(n / 1_000)}K downloads`
	return `${n} downloads`
}
</script>

<template>
	<HomeShelf v-if="hits.length > 0" :title="title">
		<HomeTile
			v-for="hit in hits"
			:key="hit.project_id"
			:title="hit.title"
			:subtitle="formatDownloads(hit.downloads)"
			:image="hit.featured_gallery || hit.icon_url"
			:sharp="!!hit.featured_gallery"
			:show-icon="!hit.featured_gallery"
			:icon="hit.featured_gallery ? hit.icon_url : null"
			@click="router.push(`/project/${hit.slug ?? hit.project_id}`)"
		/>
	</HomeShelf>
</template>
