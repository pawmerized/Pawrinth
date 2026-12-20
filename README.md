<p align="center">
	<img src=".github/assets/pawrinth-banner.png" alt="Pawrinth, a Minecraft launcher for Modrinth and CurseForge" width="100%">
</p>

<p align="center">
	<a href="https://github.com/pawmerized/Pawrinth/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/pawmerized/Pawrinth?style=for-the-badge&color=1bd96a&labelColor=1a1d22&label=release"></a>
	<a href="https://github.com/pawmerized/Pawrinth/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/pawmerized/Pawrinth/total?style=for-the-badge&color=1bd96a&labelColor=1a1d22"></a>
	<a href="https://github.com/pawmerized/Pawrinth/actions/workflows/pawrinth-checks.yml"><img alt="Checks" src="https://img.shields.io/github/actions/workflow/status/pawmerized/Pawrinth/pawrinth-checks.yml?branch=main&style=for-the-badge&labelColor=1a1d22&label=checks"></a>
	<a href="#license"><img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-1bd96a?style=for-the-badge&labelColor=1a1d22"></a>
	<a href="https://discord.gg/HDVG4TmuB7"><img alt="Discord" src="https://img.shields.io/badge/discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white&labelColor=1a1d22"></a>
</p>

<p align="center">
	<a href="https://github.com/pawmerized/Pawrinth/releases/latest/download/Pawrinth-Setup.exe"><b>Download for Windows</b></a>
	&nbsp;·&nbsp;
	<a href="https://github.com/pawmerized/Pawrinth/releases">Release notes</a>
	&nbsp;·&nbsp;
	<a href="https://discord.gg/HDVG4TmuB7">Discord server</a>
	&nbsp;·&nbsp;
	<a href="https://github.com/pawmerized/Pawrinth/issues/new/choose">Report a problem</a>
</p>

Pawrinth is a Minecraft launcher for mods and modpacks from Modrinth, CurseForge and Technic. Browse, install, update and play from one place, keep a library of the mods you always use, make it look the way you like, and undo an update that broke something. It can also play Minecraft 26.3 with Horizon. It keeps itself up to date, and it has no ads or tracking.

<p align="center">
	<img src=".github/assets/screenshots/home.png" alt="Pawrinth's home screen with a Modrinth modpack, a Fabric instance and a Horizon instance" width="100%">
</p>

## Features

### Modrinth and CurseForge in one launcher

- **Browse both** from the same Discover page, with the same filters, project pages, versions and creator pages.
- **One-click installs.** Inside an instance, Install picks the newest version that fits its Minecraft version and loader, and brings its required dependencies along. Mods whose authors only allow downloads from CurseForge's website open their download page instead, and Pawrinth adds the file once your browser has saved it.
- **CurseForge modpacks** install and update like Modrinth ones, with progress, pausing and retrying in the download manager. Files an author keeps off other apps are listed before anything is installed, and the instance can add them afterwards through a guided download from CurseForge's website. Updates keep your worlds, your own config changes and the mods you turned off.
- **Export for CurseForge.** Share an instance as a CurseForge `.zip` as well as a Modrinth `.mrpack`, so friends on either app can play the same pack.
- **Technic modpacks** have their own tab on the Modpacks page and install as new instances, with their Forge, Fabric or NeoForge version read from the pack itself.
- **Mods from anywhere get recognised.** Jars from Technic, the FTB App, other launchers or a folder you copied in are matched to Modrinth or CurseForge by their exact file, so they get updates too. Check mods also finds the same mod installed twice, even from different sites, and removes the extra copy only when you say so.
- **Import a `.zip`:** a CurseForge modpack you already downloaded, or an instance exported from Prism Launcher or MultiMC.
- **Import from the FTB App** without downloading packs again, with the pack's loader, mods, configs and worlds.
- **Import from the Modrinth App** too, with each instance's name, icon, Minecraft version, loader, mods, configs and worlds. The Modrinth App keeps everything it had. Its settings can come along as well, and you choose which.
- **Installed means installed,** whichever site you browse. A mod you got from Modrinth shows as installed on CurseForge and the other way round, so nothing is added twice.
- **Modpack updates for every pack** from Modrinth, CurseForge and Technic, with a badge in the library when one is out. An update never moves a pack to another Minecraft version.
- **Copy to another instance:** mods, resource packs, shaders and worlds, with the right version picked for the other instance. Mods you turned off stay off.
- **One-click server packs:** a server folder with the mod loader, start scripts and every mod except the client-only ones.

CurseForge works out of the box with Pawrinth's own API key, through CurseForge's official API. You can add a key of your own under Settings instead, which Pawrinth keeps in Windows' credential store and only sends to CurseForge, or turn on the community proxy curse.tools there. [How both work](PAWRINTH.md#curseforge).

<p align="center">
	<img src=".github/assets/screenshots/curseforge.png" alt="Browsing CurseForge modpacks in Pawrinth" width="49%">
	<img src=".github/assets/screenshots/instance.png" alt="An instance with mods from both Modrinth and CurseForge" width="49%">
</p>

### Your mod library

- **Save the mods you always use,** such as Sodium, Iris or JEI, by searching Modrinth and CurseForge right in Settings, or from any mod's menu in an instance.
- **New instances get them on their own,** each in a version made for that instance's Minecraft version and loader, with its dependencies. A mod that's already there, from either site, isn't added twice.
- **Saving never installs anything.** Turn a mod's New instances switch off to just keep it in the list.

<p align="center">
	<img src=".github/assets/screenshots/mod-library.png" alt="The mod library in Pawrinth's settings, with mods from Modrinth and CurseForge" width="100%">
</p>

### Horizon

[Horizon](https://playhorizon.dev) is a fan-made rebuild of Minecraft 26.3 in Rust.

- **Play with Horizon** by choosing it as the loader in Create instance, or by turning it on in a vanilla 26.3 instance's settings. Pawrinth downloads it only when you ask, checks every build against Horizon's signing key, and builds its game files from your own copy of Minecraft.
- **Horizon's own resource packs and shaders.** A Horizon instance's Discover has just two tabs, Resource Packs and Shaders, both from Horizon's own registry, with the same search, sorting, category filters and pages as the rest of Pawrinth. Every way into Discover for a Horizon instance opens these, never another site's pages.
- **Checked downloads:** only versions made for the instance's Minecraft version are offered, revoked files never are, and each download must match the size and checksum in Horizon's registry before it's installed.
- **Kept per instance:** packs go into that instance's own `resourcepacks` and `shaderpacks` folders, where Horizon reads them, and show in its content list with their names, icons, versions and authors. Turn them off, remove them or update them like any other content.

<p align="center">
	<img src=".github/assets/screenshots/horizon.png" alt="Horizon's resource packs in a Horizon instance's Discover page, with category filters" width="49%">
	<img src=".github/assets/screenshots/horizon-instance.png" alt="Horizon packs in a Horizon instance's content list" width="49%">
</p>

### Make it yours

- **Themes:** Winter with falling snow, Midnight, Nord, Dracula, Catppuccin, Gruvbox and more, or build your own in the theme editor with a live preview.
- **Accent color and UI scale** for the whole app.
- **Pop-out windows:** middle-click a mod, pack or any other project to open its page in a window of its own.
- **Classic pages:** prefer how the content, library, worlds and browse pages looked before Modrinth's December 2026 redesign? One switch brings them back.
- **Logos:** keep the paw, pick Mochi the cat or Nova the unicorn, two pixel-art characters drawn for Pawrinth, or use your own picture at the size you choose. The logo you pick shows in the title bar, on the loading screen and on the taskbar.
- **Backgrounds:** your own picture or GIF behind the app, with blur, dimming and fit.
- **Theme files** to share a look with friends. A theme gallery for browsing other people's themes is coming.

<p align="center">
	<img src=".github/assets/screenshots/themes.png" alt="Pawrinth with the Catppuccin Mocha theme and a pixel-art night background" width="100%">
</p>

### Updates you can undo

- **Update all, safely.** Every update is recorded, and the update history rolls an instance back to how it was, file for file.
- **Snapshots and compare:** save an instance's content before a big change, and compare two instances side by side.
- **World backups on a schedule:** hourly, daily or weekly, keeping as many as you choose, with restores that back up the current world first.
- **Crash help:** common crash causes are pointed out in the logs, saying what's certain and what's only likely, with a button to the settings that fix it.
- **Java argument checks:** custom Java arguments are checked against the instance's Java version, memory and loader before they're saved, with suggestions that suit them.

### And more

- **Discord status:** shows what you're playing, with buttons for friends to install Pawrinth or join its Discord server.
- **Skins:** a live skin gallery with search, 3D previews and favorites, and any player's current skin by username.
- **Memory that fits your PC:** when a pack recommends an amount of RAM, its instance starts with it, trimmed so Windows keeps enough. Change it and it stays yours.
- **Streamer mode:** hides account names, avatars, friends and folder paths on screen and in logs.
- **Setup wizard** on first launch: choose a look and layout, and bring over instances from other launchers.
- **Pawrinth News** from this repository, right in the app.
- **Updates itself.** New releases download in the background and install when you restart, just like Modrinth App. Every update is checked against Pawrinth's signing key.
- **Next to Modrinth App:** its own folder, data and shortcuts, so both can be installed at once.
- **No ads, no analytics, no error reporting to third parties,** and no Modrinth Hosting.

Everything Modrinth App does is still here: instances, Microsoft sign-in, Modrinth accounts and friends, shared instances, worlds, screenshots, logs, and imports from Prism, MultiMC, ATLauncher, GDLauncher and CurseForge.

<p align="center">
	<img src=".github/assets/screenshots/skins.png" alt="Pawrinth's skin gallery" width="100%">
</p>

## Install

1. Download **[Pawrinth-Setup.exe](https://github.com/pawmerized/Pawrinth/releases/latest/download/Pawrinth-Setup.exe)** from the latest release.
2. Run it. It installs for your Windows account only, so it doesn't ask for administrator permission.

Windows may warn about the installer the first time, because it isn't signed with a code signing certificate yet. Choose **More info**, then **Run anyway**.

**Updating:** Pawrinth checks for new releases on its own, downloads them in the background and shows **Reload to update** in the title bar. Closing Pawrinth installs a downloaded update too. Your instances, worlds and settings are kept.

**Uninstalling** from Windows' Installed apps keeps your instances unless you tick the option to remove them.

Pawrinth is Windows only for now.

## Building from source

You'll need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) (the version in `.nvmrc`) and [pnpm](https://pnpm.io).

```bash
pnpm install
cp packages/app-lib/.env.prod packages/app-lib/.env
pnpm app:dev
```

To build the installer, run `pnpm exec tauri build --config tauri-release.conf.json --bundles nsis` from `apps/app`, with `TAURI_SIGNING_PRIVATE_KEY` set. How releases, updates, the news feed, the Discord status and CurseForge work is in **[PAWRINTH.md](PAWRINTH.md)**.

## Community and support

- **Discord:** [discord.gg/HDVG4TmuB7](https://discord.gg/HDVG4TmuB7)
- **Problems and ideas:** [GitHub issues](https://github.com/pawmerized/Pawrinth/issues/new/choose)

Please report problems with Pawrinth here rather than to Modrinth, since they may come from Pawrinth's own changes.

## Privacy

Pawrinth sends nothing to its developer: no analytics, telemetry, crash reports or ads. [PRIVACY.md](PRIVACY.md) lists every service it contacts and when, and [TERMS.md](TERMS.md) has the terms of service.

## License

Pawrinth is built on the open-source code of [Modrinth App](https://github.com/modrinth/code) by the Modrinth team and contributors, and like it is free software under the [GNU General Public License, version 3](apps/app/LICENSE). Other folders keep their own licenses, listed in [COPYING.md](COPYING.md). What Pawrinth changed is described in [PAWRINTH.md](PAWRINTH.md).

Pawrinth isn't affiliated with or endorsed by Rinth, Inc., CurseForge or Overwolf, Mojang or Microsoft. Minecraft is a trademark of Mojang AB.
