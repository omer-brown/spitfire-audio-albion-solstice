<h1 align="center">Spitfire Audio Albion Solstice - Cinematic Folk Ensemble Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Spitfire Audio Albion Solstice - folk orchestra library, cinematic scoring textures, film and TV composition, British folk samples</i></p>

<p align="center"><img src="./assets/cover.png" alt="Spitfire Audio Albion Solstice on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://omer-brown.github.io/spitfire-audio-albion-solstice/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Solstice Bowls and Harmonium patch set to the Hall ensemble folder, with velocity-mapped bow pressure layers.
* Improved streaming performance on the Wisps and Whispers long articulations, reducing voice dropouts during sustained chord writing.
* Fixed an issue where the Attack knob on the Strung Shanti patch reset to its default after reopening a saved project in Kontakt 7.
* Rebuilt the Ostinato Builder engine so pattern sync follows host tempo changes without restarting the playback position.
* Removed the legacy 32-bit plugin mirror, so the Windows installer now registers VST3 and AAX only.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-18 | Bowls and Harmonium patches, ostinato tempo sync, VST3 only |
| 2026.2 | 2025-11-04 | Wisps streaming rewrite, Attack knob fix, installer cleanup |
| 2026.1 | 2025-08-22 | New Hall reverb impulses, mic mix presets, CPU tuning |
| 2025.6 | 2025-05-13 | Ostinato Builder patterns, phrase library expansion, bug fixes |
| 2025.5 | 2025-02-27 | Purge unused samples, faster library load, NKS mapping |

## Core features

* Layers folk instruments with orchestral sections across a single unified ensemble engine.
* Ships Articulation Switcher pages for shorts, longs, bows, plucks, and breath-driven patches.
* Includes the Ostinato Builder for tempo-synced phrase patterns and evolving string beds.
* Provides Close, Tree, and Hall mic channels with per-mic level and pan control.
* Supports NKS mapping for Komplete Kontrol keyboards and Maschine hardware.
* Delivers patches for Kontakt 7 and the free Kontakt 8 Player, in VST3 and AAX formats.
* Bundles a curated set of reverb impulses recorded in a large scoring stage.
* Stores all patch settings and mic mixes inside the library snapshot presets.

## Migration from previous versions

Version 2026.3 drops the legacy 32-bit plugin mirror and moves all patch content into the new VST3 and AAX containers, so projects that still reference the old 32-bit path will load with a missing plugin warning until you re-point them. Snapshot presets from 2025.6 and earlier are read correctly, but the Attack knob fix means a handful of saved Strung Shanti presets will sound slightly different on first load and should be re-saved.

Before updating, open Kontakt and export your custom snapshots from the library's Snapshot folder to a backup directory such as Documents\Albion Solstice Backup. Then run the 2026.3 installer, let it finish registering the VST3 plugin, and reopen Kontakt to confirm the library appears under the Libraries tab. If you keep a host template that points to the old 32-bit plugin, re-scan your VST3 folder in your DAW and re-link those tracks.
​
## FAQ

### Does Albion Solstice work with the free Kontakt 8 Player?
Yes. All Solstice patches load in Kontakt 8 Player, though the Ostinato Builder patterns and some mic mix snapshots require the full Kontakt 7 or 8 license.

### Can I run the library from an external drive?
Yes. Point the installer at any NTFS drive with enough free space, then add that folder to Kontakt's library list. Drive letters that change between sessions will require a re-link.
​
### How do the mic channels affect CPU load?
Each enabled mic channel streams its own samples. Close alone is the lightest option, while running Close, Tree, and Hall together roughly triples voice count and disk reads.

### Are the Ostinato Builder patterns tied to my DAW tempo?
Yes. Starting with 2026.3, the engine follows host tempo changes live, and patterns stay aligned when you change the project tempo mid-session.

## Notes

Spitfire Audio Albion Solstice is a product of Spitfire Audio Holdings Ltd. Kontakt, Komplete Kontrol, Maschine, VST3, and AAX are trademarks of their respective owners. This page is an informational release-notes body and is not affiliated with or endorsed by Spitfire Audio.

<!-- m:c16c969729 -->

