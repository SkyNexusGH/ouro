import { ref } from 'vue'

/** Ouro: image URL shown as the blurred app-wide backdrop (null = plain OLED black). */
export const backdropImage = ref<string | null>(null)

export function setBackdropImage(url: string | null | undefined) {
	backdropImage.value = url ?? null
}
