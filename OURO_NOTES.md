# Ouro: working notes

## Milestone 1 status (2026-12-02)
Done in this repo (trimmed from modrinth/code @ 7824492):
- Own identity: product name "Ouro", app ID `OuroLauncher` (data in `%APPDATA%\OuroLauncher`), deep links `ouro://`, user agent `ouro-launcher/<ver>`
- Legacy Modrinth data migration disabled (Ouro never reads Modrinth's folders)
- Ads removed (backend plugin, capability, consent UI); frontend ad helpers are no-op stubs
- Telemetry off: analytics never initialized, no opt-in, no play-time/server-play/download-stat uploads, Sentry removed
- Surveys, campaigns, promos, news feed removed
- Modrinth account sign-in, friends, Hosting, and the shared-instance Share tab removed/hidden
- CSP trimmed (no Stripe/Intercom/Sentry/Tally/Hosting nodes)
- Branding: icons from `branding/ouro-logo.png`, OuroLogo in title bar + bouncy splash, Modrinth logo/mascot/illustrations replaced, "Modrinth App" text → "Ouro"
- Default theme OLED with lime brand colors; bouncy button presses

Verified: Microsoft sign-in, plus launching vanilla and Fabric instances (tested by FiveNova).

## Must fix before public release
- [ ] **License gap:** these Modrinth crates have no license file/field: `ariadne`, `path-util`, `serde-binhum`, `minecraft-meta-manifest`, `modrinth-content-management`, `modrinth-skin-rendering`, `modrinth-app-analytics-sdk`, `modrinth-app-analytics-types`. Ask Modrinth to clarify, or replace them.
- [ ] Delete the dead analytics code + both analytics crates (currently disabled, not deleted)
- [ ] Register Ouro's own Azure app for Microsoft login (currently uses Microsoft's launcher client ID `00000000402b5328`)
- [ ] Point support links (ErrorModal, auth error help) to Ouro's Discord/site instead of support.modrinth.com
- [ ] Add Ouro contact info to the user agent once the GitHub repo exists
- [ ] Rename internal package names (`@modrinth/app`, `theseus_gui`, …) to Ouro names
- [ ] Higher-res logo (1024×1024 or SVG) for sharper large icons
- [ ] Remove leftover hidden code for Hosting, shared instances, friends, Intercom
- [x] `CREDITS.md` crediting Modrinth (Rinth, Inc.) and Polyfrost

## Known quirks
- Skin preview logs "Couldn't load texture steve.png" when no Minecraft account is signed in (cosmetic; look into during skins work)
