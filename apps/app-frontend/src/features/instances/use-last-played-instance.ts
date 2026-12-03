import { useQuery } from '@tanstack/vue-query'
import dayjs from 'dayjs'
import { computed } from 'vue'

import { useHiddenInstances } from '@/features/library/hidden-instances/use-hidden-instances'
import type { GameInstance } from '@/helpers/types'
import { instanceListQueryOptions } from '@/pages/instance/query-options'

/** Ouro: the instances sorted by most recently played (newest first), and the top one. */
export function useLastPlayedInstance() {
	const { hiddenIds } = useHiddenInstances()
	const query = useQuery(instanceListQueryOptions())

	const recent = computed<GameInstance[]>(() =>
		(query.data.value ?? [])
			.filter((instance) => !instance.launch_blocked && !hiddenIds.value.has(instance.id))
			.sort((a, b) => dayjs(b.last_played ?? b.created).diff(dayjs(a.last_played ?? a.created))),
	)
	const lastPlayed = computed<GameInstance | null>(() => recent.value[0] ?? null)

	return { recent, lastPlayed, query }
}
