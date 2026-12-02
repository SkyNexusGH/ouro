import type { App } from 'vue'
import type { Router } from 'vue-router'

// Ouro: no telemetry or remote crash reporting. Errors are only logged locally.
export function setupErrorReporting(_app: App, _router: Router): void {}
