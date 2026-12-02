<p align="center">
  <img src="branding/ouro-logo.png" alt="Ouro logo" width="120" />
</p>

<h1 align="center">Ouro</h1>

<p align="center">A free, open-source, ad-free Minecraft launcher.</p>

> **Early development.** Ouro works, but it's not released yet. There are no downloads yet; build it yourself (see below).

## Features

- **Mods from Modrinth and CurseForge:** search both, install mods, resource packs, shaders, and modpacks, with required dependencies added automatically
- **Respects mod authors:** files whose authors block third-party downloads are never downloaded; Ouro links to their CurseForge page instead
- **Drag & drop:** drop `.mrpack` or CurseForge modpack `.zip` files anywhere to create an instance; drop mods on an instance to add them
- **Install from GitHub releases:** for mods published only on GitHub
- **Fabric, Quilt, Forge, NeoForge, and vanilla**, with automatic Java management
- **Multiple Microsoft accounts**, plus offline play for accounts that own the game
- **No ads, no telemetry, no tracking.** Nothing about how you use Ouro leaves your computer.
- **OLED-black theme** with themeable accent colors

Planned: instance snapshots and rollback, a crash helper, a mod conflict checker, a theme gallery, and more. Current status and to-dos are in [`OURO_NOTES.md`](OURO_NOTES.md).

## Building from source (Windows)

You'll need:

- [Rust](https://rustup.rs/) (the repo pins its toolchain)
- [Node.js](https://nodejs.org/) 24+ and [pnpm](https://pnpm.io/)
- Visual Studio with the **Desktop development with C++** workload (includes the Windows SDK)
- A Java 17 JDK (only to build the sandbox helper), e.g. [Eclipse Temurin 17](https://adoptium.net/)

```powershell
cp packages/app-lib/.env.prod packages/app-lib/.env
$env:npm_config_manage_package_manager_versions = 'false'
pnpm install
pnpm app:dev
```

CurseForge features need a CurseForge API key. Add `CURSEFORGE_API_KEY=<your key>` to `packages/app-lib/.env` (this file is git-ignored; never commit a key). Without a key, everything else works and the CurseForge tab explains that it's not set up.

## License

Ouro is licensed under the [GNU General Public License v3.0 only](LICENSE). Some bundled packages use other open-source licenses (for example MIT/Apache-2.0); see each package's license file.

Ouro is based on other open-source projects. See [CREDITS.md](CREDITS.md).

## Disclaimer

Ouro is not an official Minecraft product and is not approved by or associated with Mojang or Microsoft. It is not affiliated with Modrinth (Rinth, Inc.), CurseForge, or Overwolf.
