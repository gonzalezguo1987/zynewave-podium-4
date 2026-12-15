<h1 align="center">Zynewave Podium 4 - Multitrack DAW and Modular Mixer on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7c3aed?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Zynewave Podium 4 - multitrack audio sequencing, modular mixer, mixdown and mastering, VST plugin hosting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Zynewave Podium 4 on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⚙️ Open Install Guide</h2>

<p align="center">
  <a href="https://gonzalezguo1987.github.io/zynewave-podium-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added offline bounce of the whole arrangement to 32-bit float WAV and FLAC from the File menu.
* Fixed a crash that occurred when reloading a saved session that referenced a missing VST3 plugin.
* Improved mixer rendering speed on large projects, cutting redraw time roughly in half during playback.
* Changed the master section so that the limiter and dither controls are stored per project instead of globally.
* Removed the deprecated DirectX plugin wrapper, since all plugin hosting now runs through VST2 and VST3.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 4.6.1 | 2026-02-11 | Offline bounce to FLAC, VST3 reload fix, faster mixer redraw |
| 4.6.0 | 2026-01-20 | Per-project master chain, new automation lane, ASIO buffer fixes |
| 4.5.3 | 2025-12-08 | Waveform cache rebuild, MIDI clock sync fix, toolbar cleanup |
| 4.5.2 | 2025-11-17 | Undo history depth raised, stem export naming fix |
| 4.5.1 | 2025-10-29 | Startup crash on multi-monitor setups, larger font scaling |

## Core features

* Modular mixer with freely routed channel strips, subgroup buses, and assignable effect chains.
* Multitrack sequencing with sample-accurate audio clips and MIDI parts on a shared timeline.
* Integrated mastering section with equalizer, dynamics, and loudness metering on the master bus.
* VST2 and VST3 plugin hosting in both instrument and effect slots.
* Automation lanes for volume, pan, send levels, and plugin parameters.
* Non-destructive editing with configurable undo history and snapshot recall.
* Rewire and MIDI clock support for syncing external hosts and hardware.
* Session files in the native .pod format, with stem and mixdown export to WAV and FLAC.
​
## Migration from previous versions

Podium 4 reads session files written by Podium 3 and earlier, but the project format now stores the master bus chain per project, so open old sessions and confirm that the limiter and dither settings match what you expect. Global audio and MIDI preferences moved from the registry to `%APPDATA%\Zynewave\Podium\libraries\settings.ini`, and the DirectX plugin wrapper was removed, so any DirectX effects need a VST equivalent before upgrading.

Before installing 4.6.1, copy your existing `libraries` folder and session files to a backup location on Windows. Run the Podium 4 installer, then use File, Import, Import settings from Podium 3 to pull in audio device, MIDI port, and key binding settings. Open one or two representative projects to confirm routing and plugin loading, then remove the backup once you are satisfied.

## FAQ

### Does Podium 4 still open my Podium 3 sessions?

Yes. Podium 3 session files load directly, and the import settings command copies device and MIDI configuration into the new preferences location. Check the master bus chain after opening older projects, since limiter and dither values are now stored per project.

### Can I keep using my existing VST2 plugins after upgrading?

VST2 hosting remains supported alongside VST3, so installed VST2 plugins continue to load without changes. Re-scan your plugin folders from the Preferences dialog after the first launch so Podium 4 rebuilds its plugin cache.

### Where are session files and settings stored in version 4.6?

Session files stay wherever you saved them, typically your own project folder. Settings live in `%APPDATA%\Zynewave\Podium\libraries\settings.ini`, and the waveform cache sits under the same Podium folder.

### How do I go back to a previous version if 4.6 causes problems?

Uninstall 4.6 from Windows Settings, Apps, then run the older Podium 4 installer. Restore your backed up `libraries` folder so your devices and key bindings return to the previous state. Sessions saved with 4.6 keep loading in older Podium 4 builds.

## Notes

Zynewave and Podium are trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. Version numbers, dates, and feature details in this page describe the Podium 4 release line as published by the vendor and may differ from the copy bundled with your installer.

<!-- m:f51bf24586 -->

