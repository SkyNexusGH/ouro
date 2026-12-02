import { ref } from 'vue'

import type { CfBlockedFile } from '@/helpers/curseforge'

/** CurseForge files the user must download by hand, shown in a global notice. */
export const blockedCurseForgeFiles = ref<CfBlockedFile[]>([])

export function addBlockedCurseForgeFiles(files: CfBlockedFile[]) {
	const seen = new Set(blockedCurseForgeFiles.value.map((f) => `${f.project_id}:${f.file_name}`))
	const fresh = files.filter((f) => !seen.has(`${f.project_id}:${f.file_name}`))
	if (fresh.length > 0) blockedCurseForgeFiles.value = [...blockedCurseForgeFiles.value, ...fresh]
}

export function clearBlockedCurseForgeFiles() {
	blockedCurseForgeFiles.value = []
}
