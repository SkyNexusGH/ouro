import { invoke } from '@tauri-apps/api/core'

export type GhAsset = { name: string; download_url: string; size: number; downloads: number }
export type GhRelease = {
	tag: string
	name: string
	prerelease: boolean
	published_at: string | null
	html_url: string
	assets: GhAsset[]
}
export type GhRepoReleases = { repo: string; releases: GhRelease[] }

export async function githubGetReleases(repo: string): Promise<GhRepoReleases> {
	return await invoke('plugin:github|github_get_releases', { repo })
}

export async function githubInstallAsset(
	instanceId: string,
	repo: string,
	downloadUrl: string,
): Promise<string> {
	return await invoke('plugin:github|github_install_asset', { instanceId, repo, downloadUrl })
}
