# Ouro: releasing, and the milestones that need decisions

## How to publish a release (Milestone 7)

The pipeline is in `.github/workflows/release.yml`. One-time setup on GitHub (repository **Settings**):

1. **Secrets and variables → Actions → New repository secret**
   - `TAURI_SIGNING_PRIVATE_KEY`: paste the full contents of `C:\Users\patka\.ouro\ouro-updater.key`.
     This key signs updates. **Back it up somewhere safe** (e.g. a password manager). If it's lost, existing installs can't receive updates.
   - `CURSEFORGE_API_KEY`: once CurseForge approves the application (optional until then).
   - `OURO_DISCORD_APP_ID`: see "Discord status" below (optional).
2. **Website (Cloudflare Pages):** the site in `website/` is plain HTML with no build step. In the Cloudflare dashboard: **Workers & Pages → Create → Pages → Connect to Git**, pick `SkyNexusGH/ouro`, set **Framework preset: None**, leave **Build command** empty, and set **Build output directory: `website`**. Cloudflare republishes the site whenever `website/` changes on `main`.

Then, to release version 0.1.0:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

GitHub builds the Windows installer (and an experimental Linux build), and creates a **draft** release with the installer and the `latest.json` update feed. Check the draft, then click **Publish**. Installed copies of Ouro check `latest.json` and update themselves.
Tags with `-beta` (e.g. `v0.2.0-beta.1`) become pre-releases.

Bump the version in `apps/app-frontend/package.json` before each release.

### Still needed before a wide public release

- [ ] **Code signing (Windows):** without it, Windows SmartScreen warns "Windows protected your PC". Free option for open source: [SignPath Foundation](https://signpath.org/). Paid: Azure Trusted Signing, or a certificate from a CA.
- [ ] **Microsoft login approval:** register Ouro's own app in Azure and apply for Minecraft API access; Ouro currently uses Microsoft's own launcher client ID (`packages/app-lib/src/state/minecraft_auth.rs`).
- [ ] **License gap:** some Modrinth helper packages have no license file (see `OURO_NOTES.md`). Ask Modrinth or replace them.
- [ ] **Discord server** for support, then point the in-app help links at it.

### Discord status (Rich Presence)

1. Go to <https://discord.com/developers/applications> → **New Application** → name it **Ouro**.
2. Copy the **Application ID**.
3. In **Rich Presence → Art Assets**, upload the logo with the key **`ouro_logo`**.
4. Put the ID in `packages/app-lib/.env` as `OURO_DISCORD_APP_ID=...` (and as a GitHub secret for releases).

Until then Discord status stays off (it no longer shows "Modrinth App").

## Milestone 8: Friends & online status (needs a decision)

Friends needs a small always-on server that every Ouro instance connects to. Design:

- **Identity without passwords:** players prove they own their Minecraft account with Mojang's session server (the same "join server" check Minecraft servers use), so Ouro never handles passwords and there are no extra accounts.
- **What it stores:** Minecraft UUID, display name, friend list, and an online/playing status (instance name is opt-in). Nothing else.
- **Hosting options:**
  - **Cloudflare Workers + Durable Objects:** free tier fits a small launcher; WebSockets for live status.
  - **Supabase (Postgres + Realtime):** free tier, easy to start; pauses after a week without activity on the free plan.
  - **Your own small VPS:** about $5/month, full control.
- **Privacy:** add a Privacy setting to appear offline, and keep the "no tracking" promise (no analytics on the server).

**Your decision:** which host (and whether you're OK with a possible monthly cost later).

## Milestone 9: Add-ons (needs a design pass)

Add-ons run code written by other people, so safety comes first:

1. **Phase 1 (safe, no code):** shareable **theme files** and **skin packs** (JSON + images) that users can import. Builds on the theme gallery and `branding/skins`.
2. **Phase 2 (sandboxed code):** WebAssembly add-ons with a tiny permission-based API (e.g. "add a button on the instance page", "read this instance's mod list"), each permission shown to the user on install.
3. Never: add-ons with direct file system or network access.

## Milestone 10: macOS & Linux

- **Linux:** an experimental build is part of the release workflow (AppImage + .deb). It needs testing on a real Linux PC.
- **macOS:** needs an Apple Developer account ($99/year) to sign and notarize, and a Mac to test on.
