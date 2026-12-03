import { computed, ref, watch } from 'vue'

/**
 * Ouro themes: an accent color (with a lighter partner for gradients) and an
 * optional subtle tint for the graphite surfaces. The background (instance
 * art / none / custom image) is a separate per-device choice.
 */
export type OuroTheme = {
	id: string
	name: string
	description: string
	accent: string
	accentPale: string
	/** Color mixed lightly into the panels; null keeps them neutral graphite. */
	tint: string | null
}

export const OURO_THEMES: OuroTheme[] = [
	{
		id: 'lime',
		name: 'Lime',
		description: 'The original Ouro look.',
		accent: '#4dff00',
		accentPale: '#d8ffa8',
		tint: null,
	},
	{
		id: 'frost',
		name: 'Frost',
		description: 'Pure monochrome, white on black.',
		accent: '#f7f7f8',
		accentPale: '#9aa0ab',
		tint: null,
	},
	{
		id: 'aqua',
		name: 'Aqua',
		description: 'Cool cyan with a deep-sea tint.',
		accent: '#00e5ff',
		accentPale: '#b8f6ff',
		tint: '#00404d',
	},
	{
		id: 'ocean',
		name: 'Ocean',
		description: 'Bright blue over navy panels.',
		accent: '#3d7bff',
		accentPale: '#a9c4ff',
		tint: '#0b1d4a',
	},
	{
		id: 'violet',
		name: 'Violet',
		description: 'Electric purple, End-dimension vibes.',
		accent: '#9b6bff',
		accentPale: '#dccbff',
		tint: '#24124a',
	},
	{
		id: 'rose',
		name: 'Rose',
		description: 'Hot pink with a cherry-blossom tint.',
		accent: '#ff4f9a',
		accentPale: '#ffc0dc',
		tint: '#3d0d24',
	},
	{
		id: 'ember',
		name: 'Ember',
		description: 'Nether orange over warm charcoal.',
		accent: '#ff6a2b',
		accentPale: '#ffc29e',
		tint: '#3d1606',
	},
	{
		id: 'gold',
		name: 'Gold',
		description: 'Shiny gold, like a full inventory of ingots.',
		accent: '#ffc531',
		accentPale: '#ffe8a3',
		tint: '#3a2c06',
	},
]

export type BackgroundMode = 'instance' | 'none' | 'image'

type StoredPrefs = { themeId: string; background: BackgroundMode }

const PREFS_KEY = 'ouro-theme'
const DEFAULT_PREFS: StoredPrefs = { themeId: 'lime', background: 'instance' }

function readPrefs(): StoredPrefs {
	try {
		const raw = localStorage.getItem(PREFS_KEY)
		if (!raw) return { ...DEFAULT_PREFS }
		const parsed = JSON.parse(raw) as Partial<StoredPrefs>
		return {
			themeId: OURO_THEMES.some((t) => t.id === parsed.themeId)
				? (parsed.themeId as string)
				: DEFAULT_PREFS.themeId,
			background: ['instance', 'none', 'image'].includes(parsed.background as string)
				? (parsed.background as BackgroundMode)
				: DEFAULT_PREFS.background,
		}
	} catch {
		return { ...DEFAULT_PREFS }
	}
}

const initial = readPrefs()
export const themeId = ref(initial.themeId)
export const backgroundMode = ref<BackgroundMode>(initial.background)
export const currentTheme = computed(
	() => OURO_THEMES.find((t) => t.id === themeId.value) ?? OURO_THEMES[0],
)

watch([themeId, backgroundMode], () => {
	try {
		localStorage.setItem(
			PREFS_KEY,
			JSON.stringify({ themeId: themeId.value, background: backgroundMode.value }),
		)
	} catch {
		// Storage unavailable: the choice applies for this session only.
	}
})

// Base graphite surfaces (same as the OLED theme in variables.scss).
const SURFACES: Record<string, string> = {
	'--surface-1-5': '#070709',
	'--surface-2': '#09090b',
	'--surface-2-5': '#0b0b0e',
	'--surface-3': '#0e0e12',
	'--surface-4': '#16161b',
	'--surface-5': '#1f1f26',
}
// How strongly the tint shows on each surface level (raised panels get a bit more).
const TINT_STRENGTH: Record<string, number> = {
	'--surface-1-5': 6,
	'--surface-2': 8,
	'--surface-2-5': 9,
	'--surface-3': 11,
	'--surface-4': 13,
	'--surface-5': 15,
}

function hexToRgb(hex: string): [number, number, number] {
	const value = hex.replace('#', '')
	return [0, 2, 4].map((i) => Number.parseInt(value.slice(i, i + 2), 16)) as [
		number,
		number,
		number,
	]
}

/** Writes the theme's colors onto <html>, overriding the stylesheet defaults. */
export function applyTheme(theme: OuroTheme = currentTheme.value) {
	const style = document.documentElement.style
	const [r, g, b] = hexToRgb(theme.accent)
	const rgba = (alpha: number) => `rgba(${r}, ${g}, ${b}, ${alpha})`
	const vars: Record<string, string> = {
		'--ouro-lime': theme.accent,
		'--ouro-lime-pale': theme.accentPale,
		'--ouro-accent-rgb': `${r}, ${g}, ${b}`,
		'--ouro-gradient': `linear-gradient(90deg, ${theme.accent}, ${theme.accentPale})`,
		'--color-brand': theme.accent,
		'--color-green': theme.accent,
		'--color-green-bg': rgba(0.12),
		'--color-green-highlight': rgba(0.12),
	}
	for (const [name, base] of Object.entries(SURFACES)) {
		vars[name] = theme.tint
			? `color-mix(in srgb, ${base} ${100 - TINT_STRENGTH[name]}%, ${theme.tint})`
			: base
	}
	for (const [name, value] of Object.entries(vars)) style.setProperty(name, value)
}

watch(currentTheme, (theme) => applyTheme(theme))

// ---------- custom background image (stored in IndexedDB on this device) ----------

const DB_NAME = 'ouro'
const STORE = 'backgrounds'
const IMAGE_KEY = 'custom'

function openDb(): Promise<IDBDatabase> {
	return new Promise((resolve, reject) => {
		const request = indexedDB.open(DB_NAME, 1)
		request.onupgradeneeded = () => request.result.createObjectStore(STORE)
		request.onsuccess = () => resolve(request.result)
		request.onerror = () => reject(request.error)
	})
}

export const customBackgroundUrl = ref<string | null>(null)

export async function loadCustomBackground() {
	try {
		const db = await openDb()
		const blob = await new Promise<Blob | undefined>((resolve, reject) => {
			const request = db.transaction(STORE).objectStore(STORE).get(IMAGE_KEY)
			request.onsuccess = () => resolve(request.result as Blob | undefined)
			request.onerror = () => reject(request.error)
		})
		if (customBackgroundUrl.value) URL.revokeObjectURL(customBackgroundUrl.value)
		customBackgroundUrl.value = blob ? URL.createObjectURL(blob) : null
	} catch {
		customBackgroundUrl.value = null
	}
}

export async function saveCustomBackground(file: Blob) {
	const db = await openDb()
	await new Promise<void>((resolve, reject) => {
		const tx = db.transaction(STORE, 'readwrite')
		tx.objectStore(STORE).put(file, IMAGE_KEY)
		tx.oncomplete = () => resolve()
		tx.onerror = () => reject(tx.error)
	})
	await loadCustomBackground()
	backgroundMode.value = 'image'
}

/** Call once at startup, before the app mounts, so there's no flash of the default theme. */
export function initOuroTheme() {
	applyTheme()
	void loadCustomBackground()
}
