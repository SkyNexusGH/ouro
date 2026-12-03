import { invoke } from '@tauri-apps/api/core'

import { get_project } from '@/helpers/cache.js'
import { get_installed_project_ids, install_project_with_dependencies } from '@/helpers/instance'

export type CrashCause = { title: string; detail: string; fix: string }
export type CrashAnalysis = {
	source_file: string
	causes: CrashCause[]
	mods: string[]
	excerpt: string[]
}

export type ModIssue = {
	kind: 'duplicate' | 'wrong_loader'
	title: string
	detail: string
	files: string[]
}

/** Explains a crash from the last few minutes, or null if there wasn't one. */
export async function analyzeRecentCrash(
	instanceId: string,
	withinMinutes = 5,
): Promise<CrashAnalysis | null> {
	return await invoke('plugin:github|ouro_analyze_crash', { instanceId, withinMinutes })
}

export async function checkMods(instanceId: string): Promise<ModIssue[]> {
	return await invoke('plugin:github|ouro_check_mods', { instanceId })
}

/**
 * Well-known performance mods on Modrinth, per loader. Each is installed only
 * if it has a version for the instance's Minecraft version and loader.
 */
const PERFORMANCE_PACKS: Record<string, { slug: string; name: string }[]> = {
	fabric: [
		{ slug: 'sodium', name: 'Sodium' },
		{ slug: 'lithium', name: 'Lithium' },
		{ slug: 'ferrite-core', name: 'FerriteCore' },
		{ slug: 'entityculling', name: 'Entity Culling' },
		{ slug: 'immediatelyfast', name: 'ImmediatelyFast' },
		{ slug: 'modernfix', name: 'ModernFix' },
		{ slug: 'dynamic-fps', name: 'Dynamic FPS' },
	],
	quilt: [
		{ slug: 'sodium', name: 'Sodium' },
		{ slug: 'lithium', name: 'Lithium' },
		{ slug: 'ferrite-core', name: 'FerriteCore' },
		{ slug: 'entityculling', name: 'Entity Culling' },
		{ slug: 'immediatelyfast', name: 'ImmediatelyFast' },
		{ slug: 'dynamic-fps', name: 'Dynamic FPS' },
	],
	forge: [
		{ slug: 'embeddium', name: 'Embeddium' },
		{ slug: 'ferrite-core', name: 'FerriteCore' },
		{ slug: 'modernfix', name: 'ModernFix' },
		{ slug: 'entityculling', name: 'Entity Culling' },
	],
	neoforge: [
		{ slug: 'sodium', name: 'Sodium' },
		{ slug: 'ferrite-core', name: 'FerriteCore' },
		{ slug: 'modernfix', name: 'ModernFix' },
		{ slug: 'entityculling', name: 'Entity Culling' },
	],
}

export type PerformancePackResult = {
	installed: string[]
	alreadyHad: string[]
	unavailable: string[]
}

export function performancePackFor(loader: string) {
	return PERFORMANCE_PACKS[loader] ?? []
}

/** Installs the performance pack for an instance, skipping mods it already has. */
export async function installPerformancePack(
	instanceId: string,
	loader: string,
	gameVersion: string,
): Promise<PerformancePackResult> {
	const pack = performancePackFor(loader)
	const result: PerformancePackResult = { installed: [], alreadyHad: [], unavailable: [] }
	const installed = new Set(await get_installed_project_ids(instanceId).catch(() => []))
	for (const mod of pack) {
		try {
			const project = (await get_project(mod.slug, 'stale_while_revalidate')) as {
				id: string
			} | null
			if (!project?.id) {
				result.unavailable.push(mod.name)
				continue
			}
			if (installed.has(project.id)) {
				result.alreadyHad.push(mod.name)
				continue
			}
			await install_project_with_dependencies(instanceId, {
				project_id: project.id,
				content_type: 'mod',
				selected: { game_versions: [gameVersion], loaders: [loader] },
			})
			result.installed.push(mod.name)
		} catch {
			// No compatible version for this Minecraft version/loader, or a download problem.
			result.unavailable.push(mod.name)
		}
	}
	return result
}
