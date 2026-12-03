# Ouro skin packs

Drop skins here to bundle them with Ouro. Each folder is one pack (its name is shown in the Skins page).

```
branding/skins/
  Ouro Classics/
    Night Runner.png        <- classic arms (like Steve)
    Lime Scout.slim.png     <- slim arms (like Alex)
```

Rules:
- Skins must be standard Minecraft skin PNGs: 64x64 (or old-style 64x32).
- Only add skins you made, commissioned, or have permission to redistribute.
  Paid Mojang/Marketplace packs (e.g. Xbox 360 Skin Pack 1-6) can't be bundled.

Then rebuild the skin list:

```powershell
node scripts/gen-ouro-skins.mjs
```
