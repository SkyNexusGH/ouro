<script setup lang="ts">
import {
	injectAuth,
	injectNotificationManager,
	injectUserPreferences,
	provideAppearanceSettings,
	Toggle,
} from '@modrinth/ui'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import { platform } from '@tauri-apps/plugin-os'
import { computed } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { type ColorTheme, type DarkTheme, isDarkTheme, useTheme } from '@/composables/use-theme.ts'
import { type AppSettings, appSettingsKeys, get, set } from '@/helpers/settings.ts'

const theme = useTheme()
const appSettings = useAppSettings()
const auth = injectAuth()
const { handleError } = injectNotificationManager()
const { updatePreferences } = injectUserPreferences()
const queryClient = useQueryClient()
const os = platform()

type AppearanceSettingKey =
	| 'theme'
	| 'sync_theme_across_devices'
	| 'advanced_rendering'
	| 'native_decorations'

type AppearanceSettings = Pick<AppSettings, AppearanceSettingKey>

function readAppearanceSettings(): AppearanceSettings {
	return {
		theme: theme.preferred,
		sync_theme_across_devices: theme.syncAcrossDevices,
		advanced_rendering: theme.advancedRendering,
		native_decorations: appSettings.nativeDecorations,
	}
}

function applyAppearanceSettings(value: AppearanceSettings, preferredDark?: DarkTheme): void {
	if (preferredDark) {
		theme.preferredDark = preferredDark
	} else if (isDarkTheme(value.theme)) {
		theme.preferredDark = value.theme
	}
	theme.preferred = value.theme
	theme.syncAcrossDevices = value.sync_theme_across_devices
	theme.advancedRendering = value.advanced_rendering
	appSettings.nativeDecorations = value.native_decorations
}

const settingsMutation = useMutation({
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	networkMode: 'always',
	mutationFn: async (patch: Partial<AppearanceSettings>) => {
		await set({ ...(await get()), ...patch })
	},
	onMutate: async (patch) => {
		const previousAppearance = readAppearanceSettings()
		const previousPreferredDark = theme.preferredDark
		applyAppearanceSettings({ ...previousAppearance, ...patch })

		await queryClient.cancelQueries({ queryKey: appSettingsKeys.all })
		const previousSettings = queryClient.getQueryData<AppSettings>(appSettingsKeys.all)
		if (previousSettings) {
			queryClient.setQueryData(appSettingsKeys.all, { ...previousSettings, ...patch })
		}

		return { previousAppearance, previousPreferredDark, previousSettings }
	},
	onError: (error, _patch, context) => {
		if (context) {
			applyAppearanceSettings(context.previousAppearance, context.previousPreferredDark)
			if (context.previousSettings) {
				queryClient.setQueryData(appSettingsKeys.all, context.previousSettings)
			}
		}
		handleError(error)
	},
	onSettled: async () => {
		if (queryClient.isMutating({ mutationKey: appSettingsKeys.update }) === 1) {
			await queryClient.invalidateQueries({ queryKey: appSettingsKeys.all })
		}
	},
})

const themeOptions = computed(() =>
	theme.options.filter(
		(option) => option !== 'retro' || appSettings.devMode || theme.preferred === 'retro',
	),
)

const preferredDarkTheme = computed(() => theme.preferredDark)

function setTheme(value: ColorTheme): Promise<void> {
	return settingsMutation.mutateAsync({ theme: value })
}

function setSyncAcrossDevices(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ sync_theme_across_devices: enabled })
}

function setAdvancedRendering(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ advanced_rendering: enabled })
}

function setNativeDecorations(enabled: boolean): Promise<void> {
	return settingsMutation.mutateAsync({ native_decorations: enabled })
}

provideAppearanceSettings({
	theme: {
		current: computed(() => theme.preferred),
		options: themeOptions,
		system: computed(() => (theme.native === 'light' ? 'light' : preferredDarkTheme.value)),
		preferredDark: preferredDarkTheme,
		set: setTheme,
		syncAcrossDevices: {
			value: computed(() => theme.syncAcrossDevices),
			set: setSyncAcrossDevices,
		},
		syncDisabled: computed(() => !auth.user.value),
	},
	advancedRendering: {
		value: computed(() => theme.advancedRendering),
		set: setAdvancedRendering,
	},
	nativeDecorations:
		os !== 'macos'
			? {
					value: computed(() => appSettings.nativeDecorations),
					set: setNativeDecorations,
				}
			: undefined,
	updatePreferences,
})
</script>

<template>
	<div class="flex flex-col gap-6">
		<section class="ouro-theme-card">
			<div class="ouro-theme-preview" aria-hidden="true">
				<span class="swatch swatch--bg" />
				<span class="swatch swatch--surface" />
				<span class="swatch swatch--white" />
				<span class="swatch swatch--lime" />
			</div>
			<div class="flex flex-col gap-1">
				<p class="ouro-eyebrow">Theme</p>
				<h2 class="m-0 text-xl font-semibold tracking-tight text-contrast">Ouro OLED</h2>
				<p class="m-0 text-secondary">
					True black with graphite glass panels, white highlights, and a lime accent. More themes
					and custom accent colors are planned for the theme gallery.
				</p>
			</div>
		</section>

		<div class="ouro-setting-card flex items-center justify-between gap-4 p-4">
			<div>
				<h3 id="advanced-rendering-label" class="m-0 text-lg font-semibold text-contrast">
					Glass and blur effects
				</h3>
				<p class="m-0 mt-1 text-secondary">
					Blurred backdrops, glass panels, and soft shadows. Turn this off if Ouro feels slow on
					your computer.
				</p>
			</div>
			<Toggle
				id="advanced-rendering"
				:model-value="theme.advancedRendering"
				aria-labelledby="advanced-rendering-label"
				@update:model-value="setAdvancedRendering"
			/>
		</div>

		<div v-if="os !== 'macos'" class="ouro-setting-card flex items-center justify-between gap-4 p-4">
			<div>
				<h3 id="native-decorations-label" class="m-0 text-lg font-semibold text-contrast">
					Use the system title bar
				</h3>
				<p class="m-0 mt-1 text-secondary">
					Show your operating system's normal window frame instead of Ouro's own. Requires a
					restart.
				</p>
			</div>
			<Toggle
				id="native-decorations"
				:model-value="appSettings.nativeDecorations"
				aria-labelledby="native-decorations-label"
				@update:model-value="setNativeDecorations"
			/>
		</div>
	</div>
</template>

<style scoped>
.ouro-theme-card {
	display: flex;
	align-items: center;
	gap: 1.5rem;
	padding: 1.25rem;
	border-radius: 24px;
	background: var(--ouro-card-bg);
	border: 1px solid var(--ouro-card-border);
	box-shadow: var(--ouro-card-shadow);
}

.ouro-theme-preview {
	display: grid;
	grid-template-columns: repeat(2, 1fr);
	gap: 6px;
	flex-shrink: 0;
	padding: 8px;
	border-radius: 18px;
	background: #000;
	border: 1px solid rgba(255, 255, 255, 0.08);
}

.swatch {
	width: 34px;
	height: 34px;
	border-radius: 10px;
	border: 1px solid rgba(255, 255, 255, 0.08);
}

.swatch--bg {
	background: #040405;
}

.swatch--surface {
	background: #16161b;
}

.swatch--white {
	background: #f7f7f8;
}

.swatch--lime {
	background: linear-gradient(135deg, #4dff00, #d8ffa8);
}
</style>
