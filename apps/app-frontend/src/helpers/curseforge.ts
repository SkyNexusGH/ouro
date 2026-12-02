import { invoke } from '@tauri-apps/api/core'

export type CfClass = 'mod' | 'modpack' | 'resource_pack' | 'shader_pack' | 'data_pack'
export type CfSort = 'relevance' | 'downloads' | 'updated' | 'newest'

export type CfProject = {
	id: number
	name: string
	slug: string
	summary: string
	downloads: number
	icon_url: string | null
	authors: string[]
	date_modified: string | null
	website_url: string
	class: CfClass | null
	categories: { name: string; icon_url: string | null }[]
	allows_third_party_downloads: boolean
}

export type CfSearchResults = {
	hits: CfProject[]
	total: number
	index: number
	page_size: number
}

export type CfFile = {
	id: number
	project_id: number
	display_name: string
	file_name: string
	release_type: 'release' | 'beta' | 'alpha'
	date: string
	downloads: number
	game_versions: string[]
	loaders: string[]
	sha1: string | null
	size: number
	download_url: string | null
	dependencies: { project_id: number; kind: string }[]
}

export type CfBlockedFile = {
	project_id: number
	project_name: string
	file_name: string
	page_url: string
}

export type CfInstallReport = {
	installed: string[]
	blocked: CfBlockedFile[]
	missing_dependencies: string[]
}

/** Maps a Browse route project type to a CurseForge class (null = not on CurseForge). */
export function cfClassForProjectType(projectType: string): CfClass | null {
	switch (projectType) {
		case 'mod':
			return 'mod'
		case 'modpack':
			return 'modpack'
		case 'resourcepack':
			return 'resource_pack'
		case 'shader':
			return 'shader_pack'
		case 'datapack':
			return 'data_pack'
		default:
			return null
	}
}

export async function curseforgeAvailable(): Promise<boolean> {
	return await invoke('plugin:curseforge|curseforge_available')
}

export async function curseforgeSearch(params: {
	query?: string
	class: CfClass
	gameVersion?: string
	loader?: string
	sort?: CfSort
	index?: number
	pageSize?: number
}): Promise<CfSearchResults> {
	return await invoke('plugin:curseforge|curseforge_search', params)
}

export async function curseforgeGetProject(projectId: number): Promise<CfProject> {
	return await invoke('plugin:curseforge|curseforge_get_project', { projectId })
}

export async function curseforgeGetFiles(
	projectId: number,
	gameVersion?: string,
	loader?: string,
): Promise<CfFile[]> {
	return await invoke('plugin:curseforge|curseforge_get_files', { projectId, gameVersion, loader })
}

export async function curseforgeInstall(
	instanceId: string,
	projectId: number,
	fileId?: number,
): Promise<CfInstallReport> {
	return await invoke('plugin:curseforge|curseforge_install', { instanceId, projectId, fileId })
}

export type CfConvertedModpack = {
	mrpack_path: string
	name: string
	blocked: CfBlockedFile[]
	unresolved: number
}

/** Downloads a CurseForge modpack and converts it into an .mrpack Ouro can install. */
export async function curseforgeConvertModpack(
	projectId: number,
	fileId?: number,
): Promise<CfConvertedModpack> {
	return await invoke('plugin:curseforge|curseforge_convert_modpack', { projectId, fileId })
}

/** Converts a CurseForge modpack zip on disk into an .mrpack. */
export async function curseforgeConvertModpackFile(path: string): Promise<CfConvertedModpack> {
	return await invoke('plugin:curseforge|curseforge_convert_modpack_file', { path })
}

export async function curseforgeIsModpackFile(path: string): Promise<boolean> {
	return await invoke('plugin:curseforge|curseforge_is_modpack_file', { path })
}
