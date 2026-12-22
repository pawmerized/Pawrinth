<p align="center">
	<img src=".github/assets/pawrinth-banner-winter.png" alt="Pawrinth, a Minecraft launcher for Modrinth, CurseForge and Technic" width="100%">
</p>

<p align="center">
	<a href="https://github.com/pawmerized/Pawrinth/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/pawmerized/Pawrinth?style=for-the-badge&color=1bd96a&labelColor=1a1d22&label=release"></a>
	<a href="https://github.com/pawmerized/Pawrinth/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/pawmerized/Pawrinth/total?style=for-the-badge&color=1bd96a&labelColor=1a1d22"></a>
	<a href="https://github.com/pawmerized/Pawrinth/actions/workflows/pawrinth-checks.yml"><img alt="Checks" src="https://img.shields.io/github/actions/workflow/status/pawmerized/Pawrinth/pawrinth-checks.yml?branch=main&style=for-the-badge&labelColor=1a1d22&label=checks"></a>
	<a href="#license"><img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-1bd96a?style=for-the-badge&labelColor=1a1d22"></a>
	<a href="https://discord.gg/HDVG4TmuB7"><img alt="Discord" src="https://img.shields.io/badge/discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white&labelColor=1a1d22"></a>
</p>

<h3 align="center">
	<a href="https://github.com/pawmerized/Pawrinth/releases/latest/download/Pawrinth-Setup.exe">Download for Windows</a>
</h3>

<p align="center">
	<a href="#whats-new-in-030">What's new</a>
	&nbsp;·&nbsp;
	<a href="#features">Features</a>
	&nbsp;·&nbsp;
	<a href="#install">Install</a>
	&nbsp;·&nbsp;
	<a href="#questions">Questions</a>
	&nbsp;·&nbsp;
	<a href="https://discord.gg/HDVG4TmuB7">Discord</a>
	&nbsp;·&nbsp;
	<a href="https://github.com/pawmerized/Pawrinth/issues/new/choose">Report a problem</a>
</p>

Pawrinth is a free Minecraft launcher that puts Modrinth, CurseForge and Technic in one place. Browse, install, update and play from a single app, undo an update that broke something, find the mod that crashes your game, and make it look the way you like. It has no ads and no tracking, and it keeps itself up to date.

<p align="center">
	<img src=".github/assets/screenshots/home.png" alt="Pawrinth's home screen with the Winter theme: instances in front of a snowy village at night" width="100%">
</p>

## What's new in 0.3.0

- **Two winter themes.** Winter puts your instances in front of a snowy village under northern lights. Snow Day is the same place in daylight.
- **Find the broken mod.** Pawrinth turns half of your mods off at a time and asks whether the game crashed, until the one causing it is left. About 10 launches find it among 200 mods.
- **Missing mods caught before Play,** with one click to install them or turn them back on.
- **CurseForge works right away,** without an API key of your own.
- **More mods download directly.** When an author keeps a file off other apps, Pawrinth looks for the identical file on Modrinth and in the author's GitHub releases, and installs it from there.
- **Import a `.zip`** from CurseForge, Prism Launcher or MultiMC.
- **Pop-out windows.** Middle-click a mod or pack to open its page in a window of its own.
- **Run a server pack from Pawrinth,** with a console for commands.
- **Also new:** performance mods in one click, a check of which mods are ready for a newer Minecraft version, a Storage page, Ctrl+K quick search, a build picker for Technic packs, and a folder of your choice for world backups.
- **Modrinth's redesigned pages,** with a **Classic pages** switch if you liked the old ones better.

Everything else that changed is in the [release notes](https://github.com/pawmerized/Pawrinth/releases).

## Features

### Every site in one launcher

- **Modrinth and CurseForge side by side,** with the same filters, project pages, versions and creator pages. Technic modpacks have their own tab, where you can also pick a pack's build.
- **One-click installs.** Inside an instance, Install picks the newest version that fits its Minecraft version and loader, and brings its required dependencies along.
- **Modpacks** from all three sites install with progress, pausing and retrying, and show a badge when an update is out. Updating keeps your worlds, your own config changes and the mods you turned off.
- **Installed means installed.** A mod you got from Modrinth shows as installed on CurseForge and the other way round, so nothing is added twice.
- **Mods from anywhere get recognised.** Jars from other launchers or a folder you copied in are matched by their exact file, so they get updates too.

<p align="center">
	<img src=".github/assets/screenshots/curseforge.png" alt="Browsing CurseForge modpacks in Pawrinth" width="49%">
	<img src=".github/assets/screenshots/instance.png" alt="An instance with mods from both Modrinth and CurseForge" width="49%">
</p>

<details>
<summary><b>What about mods that only CurseForge's website offers?</b></summary>

<br>

Some authors don't allow other apps to download their files from CurseForge, and no API key changes that. Pawrinth does the following instead:

1. It looks for the same file on Modrinth.
2. If it isn't there, it looks in the releases of the GitHub repository the project links to.
3. If it's in neither place, it opens the right page on CurseForge, waits for your browser to save the file, and adds it to your instance.

Only a file that matches CurseForge's checksum is ever installed. Modpacks, the mod library and copying between instances use the same lookup.

</details>

### Make it yours

- **Themes:** Winter, Snow Day, Midnight, Nord, Dracula, Catppuccin and Gruvbox, or build your own in the theme editor with a live preview and share it as a file.
- **Backgrounds:** your own picture or GIF behind the app, with blur, dimming and fit.
- **Logos:** keep the paw, pick Mochi the cat or Nova the unicorn, or use your own picture.
- **Layout:** an accent color, a UI scale, and Classic pages for the layout Modrinth had before December 2026.

<p align="center">
	<img src=".github/assets/screenshots/snow-day.png" alt="Pawrinth with the Snow Day theme" width="49%">
	<img src=".github/assets/screenshots/themes.png" alt="Pawrinth's theme settings with the list of presets" width="49%">
</p>

### Updates you can undo

- **Update history.** Every update is recorded, and you can put an instance back to how it was before any of them, file for file.
- **Snapshots and compare.** Save an instance's content before a big change, or compare two instances side by side.
- **World backups** every hour, day or week, keeping as many as you choose, in a folder you pick if you like. Restoring one backs up the current world first.
- **Crash help** points out common causes in the logs, says what's certain and what's only likely, and links to the setting that fixes it.

### Fewer crashes

- **Find the broken mod.** Pawrinth turns half of your mods off at a time, together with the mods they need, and you say whether the game crashed. When one mod is left, it offers to turn that one off and puts the others back.
- **Missing mods caught before Play.** Pawrinth checks that every mod your mods need is there and turned on, and offers to install it from Modrinth or turn it back on.
- **Ready for a new version?** shows which of your mods already have a release for a newer Minecraft version, so you know when an instance can move up.

<p align="center">
	<img src=".github/assets/screenshots/broken-mod.png" alt="Find the broken mod halfway through a search: 8 of 16 mods are on, with Play, It crashed and It worked buttons" width="49%">
	<img src=".github/assets/screenshots/missing-mods.png" alt="The missing mods window before Play, offering to install Fabric API from Modrinth" width="49%">
</p>

### Less setup for every new instance

- **Mod library.** Save the mods you always use, and new instances get them on their own, each in a version that fits.
- **Performance mods in one click:** Sodium, Lithium, FerriteCore, ModernFix, Entity Culling and ImmediatelyFast, or their older Forge counterparts, each in a version that fits. Jobs a mod you have already does are skipped.
- **Copy to another instance:** mods, resource packs, shaders and worlds, with the right version picked for the other instance.
- **Server packs.** Turn an instance into a server folder with the loader, start scripts and every mod except the client-only ones, then run it from Pawrinth's server console.
- **Export** as a Modrinth `.mrpack` or a CurseForge `.zip`, so friends on either app can play the same pack.
- **Import** from the Modrinth App, the FTB App, CurseForge, Prism Launcher, MultiMC, ATLauncher and GDLauncher, or from a `.zip`.

<p align="center">
	<img src=".github/assets/screenshots/mod-library.png" alt="The mod library in Pawrinth's settings, with mods from Modrinth and CurseForge" width="49%">
	<img src=".github/assets/screenshots/performance-mods.png" alt="Add performance mods: FerriteCore, ModernFix and ImmediatelyFast added, the jobs Sodium, Lithium and Entity Culling already do left alone" width="49%">
</p>

### Horizon

[Horizon](https://playhorizon.dev) is a fan-made rebuild of Minecraft 26.3 in Rust. Choose it as the loader in Create instance, or turn it on in a vanilla 26.3 instance's settings. Pawrinth downloads it only when you ask, checks every build against Horizon's signing key, and builds its game files from your own copy of Minecraft.

A Horizon instance's Discover page shows the resource packs and shaders from Horizon's own registry. Every download has to match the size and checksum there before it's installed.

<p align="center">
	<img src=".github/assets/screenshots/horizon.png" alt="Horizon's resource packs in a Horizon instance's Discover page, with category filters" width="49%">
	<img src=".github/assets/screenshots/horizon-instance.png" alt="Horizon packs in a Horizon instance's content list" width="49%">
</p>

### And more

- **Quick search:** Ctrl+K jumps to any instance, recently played world or server, page or setting.
- **A Storage page** that shows what takes space, and clears old logs and backups of instances you deleted.
- **Skins:** a live gallery with search, 3D previews and favorites, and any player's current skin by username.
- **Discord status** that shows what you're playing.
- **Memory that fits your PC:** a pack's recommended RAM, trimmed so Windows keeps enough.
- **Java argument checks** before a setting can stop your game from starting.
- **Streamer mode** that hides account names, avatars, friends and folder paths, on screen and in logs.
- **A setup wizard** for your first start.

Everything the Modrinth App does is still here too: Microsoft sign-in, Modrinth accounts and friends, shared instances, worlds, screenshots and logs. Only its ads, analytics and Modrinth Hosting are gone.

<p align="center">
	<img src=".github/assets/screenshots/skins.png" alt="Pawrinth's skin gallery" width="100%">
</p>

## Install

1. Download **[Pawrinth-Setup.exe](https://github.com/pawmerized/Pawrinth/releases/latest/download/Pawrinth-Setup.exe)** from the latest release.
2. Run it. It installs for your Windows account only, so it doesn't ask for administrator permission.

Windows may warn about the installer the first time, because it isn't signed with a code signing certificate yet. Choose **More info**, then **Run anyway**.

**Updating:** new releases download in the background, and Pawrinth shows **Reload to update** in the title bar. Closing it installs a downloaded update too. Every update is checked against Pawrinth's signing key, and your instances, worlds and settings are kept.

**Uninstalling** from Windows' Installed apps keeps your instances unless you tick the option to remove them.

## Questions

**Can I keep the Modrinth App installed?**
Yes. Pawrinth has its own folder, data and shortcuts, and importing from the Modrinth App leaves everything there as it was.

**Do I need a CurseForge API key?**
No. You can add your own under Settings if you want to. It's kept in Windows' credential store and only ever sent to CurseForge. [How it works](PAWRINTH.md#curseforge).

**Does the winter scene slow my game down?**
It stops moving while another window is in front, such as your game. It also holds still with Reduce motion on, or when Windows' own animations are off.

**Is there a Mac or Linux version?**
Not at the moment. Pawrinth is Windows only for now.

## Building from source

You'll need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) (the version in `.nvmrc`) and [pnpm](https://pnpm.io).

```bash
pnpm install
cp packages/app-lib/.env.prod packages/app-lib/.env
pnpm app:dev
```

To build the installer, run `pnpm exec tauri build --config tauri-release.conf.json --bundles nsis` from `apps/app`, with `TAURI_SIGNING_PRIVATE_KEY` set. A build of your own has no CurseForge key unless you set `CURSEFORGE_API_KEY`. **[PAWRINTH.md](PAWRINTH.md)** explains how every feature works and what differs from the Modrinth App.

## Community and support

- **Discord:** [discord.gg/HDVG4TmuB7](https://discord.gg/HDVG4TmuB7)
- **Problems and ideas:** [GitHub issues](https://github.com/pawmerized/Pawrinth/issues/new/choose)

Please report problems with Pawrinth here rather than to Modrinth, since they may come from Pawrinth's own changes.

## Privacy

Pawrinth sends nothing to its developer: no analytics, telemetry, crash reports or ads. [PRIVACY.md](PRIVACY.md) lists every service it contacts and when, and [TERMS.md](TERMS.md) has the terms of service.

## License

Pawrinth is built on the open-source code of the [Modrinth App](https://github.com/modrinth/code) by the Modrinth team and contributors, and like it is free software under the [GNU General Public License, version 3](apps/app/LICENSE). Other folders keep their own licenses, listed in [COPYING.md](COPYING.md).

Pawrinth isn't affiliated with or endorsed by Rinth, Inc., CurseForge or Overwolf, Mojang or Microsoft. Minecraft is a trademark of Mojang AB.
