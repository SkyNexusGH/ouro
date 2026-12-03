import { invoke } from '@tauri-apps/api/core'

export type SnapshotInfo = {
	id: string
	instance_id: string
	label: string
	created: string
	automatic: boolean
	file_count: number
	size_bytes: number
}

export async function createSnapshot(instanceId: string, label?: string): Promise<SnapshotInfo> {
	return await invoke('plugin:github|ouro_snapshot_create', { instanceId, label })
}

export async function listSnapshots(instanceId: string): Promise<SnapshotInfo[]> {
	return await invoke('plugin:github|ouro_snapshot_list', { instanceId })
}

export async function restoreSnapshot(instanceId: string, snapshotId: string): Promise<void> {
	return await invoke('plugin:github|ouro_snapshot_restore', { instanceId, snapshotId })
}

export async function deleteSnapshot(instanceId: string, snapshotId: string): Promise<void> {
	return await invoke('plugin:github|ouro_snapshot_delete', { instanceId, snapshotId })
}
