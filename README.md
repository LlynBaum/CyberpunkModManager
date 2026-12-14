# Cyberpunk 2077 Mod Manager

A fast, lightweight mod manager for **Cyberpunk 2077** on **Windows and Linux**.

No bloated accounts, complex load-order graphs, or heavy background services—just organize your downloaded `.zip`, `.rar`, and `.7z` mods into folders, build **Collections (Mod Packs)**, and install, switch packs, or go back to a clean unmodded game in one click.

---

## Features

- **Organize Mods Your Way** — Arrange your mods in folders however you like (e.g. *Core*, *Clothing*, *Vehicles*, *Visuals*). Your folders in the app match your real folders on disk.
- **Drag & Drop Import** — Drag `.zip`, `.rar`, or `.7z` mod archives straight into the window to add them to your library.
- **One-Click Install & Clear** — Install individual mods, uninstall them, or click **Clear All Mods** anytime to return to a clean vanilla game folder without touching your base game files.
- **Collections (Mod Packs)** — Create different mod lists (for example different playthroughs or characters) and install or cleanly switch between entire packs in one click.
- **Broken-Archive Protection** — Automatically checks that a mod archive matches Cyberpunk 2077's folder structure before installing, preventing badly packaged downloads from cluttering your game folder.

---

## Getting Started

1. **Download:** Grab the latest Windows or Linux release from the [**Releases**](https://github.com/LlynBaum/CyberpunkModManager/releases) page.
2. **Setup Paths:** On first launch, choose:
   - **Cyberpunk 2077 Game Directory** — your main `Cyberpunk 2077` game folder.
   - **Mods Library Directory** — the folder where you want to store your mod archives *(keeping this on the same drive as the game makes installing mods instant and uses no extra disk space)*.
3. **Add & Install Mods:**
   - Create folders to categorize your mods and drag & drop `.zip`, `.rar`, or `.7z` files into the window.
   - Click **Install** on individual mods, or click **+ Pack** to group mods into a **Collection** and switch whole loadouts at once.

---

## Linux / Steam Deck (Proton) Tip

If you play on Linux via Steam Proton and use **Cyber Engine Tweaks (CET)** or **RED4ext**, add this to your Cyberpunk 2077 **Steam Launch Options** so Proton loads them properly:

```bash
WINEDLLOVERRIDES="winmm,version=n,b" %command%
```

---

## Building from Source

Requires [Node.js](https://nodejs.org/), [Rust](https://rustup.rs/), and [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/):

```bash
npm install
npm run tauri build
```
