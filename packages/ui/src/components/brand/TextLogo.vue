<script setup lang="ts">
// Ouro: replaces Modrinth's wordmark (Modrinth branding may not be used in forks).
defineProps<{ animate?: boolean }>()
</script>

<template>
	<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 32" role="img" aria-label="Ouro">
		<defs>
			<linearGradient id="ouro-text-gradient" x1="0" x2="1" y1="0" y2="0">
				<stop offset="0" stop-color="#4dff00" />
				<stop offset="1" stop-color="#d8ffa8" />
			</linearGradient>
		</defs>
		<text
			x="0"
			y="25"
			font-size="28"
			font-weight="800"
			font-family="inherit"
			fill="url(#ouro-text-gradient)"
		>
			Ouro
		</text>
	</svg>
</template>
