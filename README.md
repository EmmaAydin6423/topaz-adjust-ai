<h1 align="center">Topaz Adjust AI - AI Photo Lighting and Color Editor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Topaz Adjust AI - AI lighting adjustments, regional color edits, raw photo editor, Windows photo software</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Topaz Adjust AI on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://emmaaydin6423.github.io/topaz-adjust-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added regional masking presets (Sky, Subject, Foreground) that seed the AI adjustment pass from the Refine Mask panel.
* Improved tone mapping speed on 16-bit TIFF and CR3 files by roughly 18% during batch export.
* Fixed a crash when reopening a saved project that referenced a moved sidecar mask file.
* Added a 32-bit TIFF export option under Export > Format and a matching depth toggle in preferences.
* Removed the legacy Detail Halo slider from the Adjust panel; its behavior is now folded into the Clarity section.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-08-11 | Regional mask presets, 32-bit TIFF export, faster batch tone mapping |
| 2026.1 | 2026-05-27 | HDR slider rewrite, CR3 support, sidecar mask save fix |
| 15.4.1 | 2026-02-03 | Bugfix for DNG color shift, GPU memory leak patched |
| 15.4 | 2025-11-18 | New AI Analyze pass, project autosave, UI density option |
| 15.3.2 | 2025-08-29 | NEF decoding fix, batch queue resume, updated AI models |

## Core features

* Applies AI-driven lighting and color adjustments to user-selected regions rather than the whole frame.
* Reads raw formats from major camera makers including CR2, CR3, NEF, ARW, DNG, and RAF.
* Generates masks automatically for sky, subject, and foreground, with manual brush and gradient refinement.
* Exports to JPEG, PNG, TIFF (8 and 16 bit), and PSD with layers preserved.
* Runs batch queues from the Export panel with per-file or shared adjustment settings.
* Saves projects as sidecar mask files so edits can be reopened and re-edited later.
* Supports GPU acceleration through DirectML with a CPU fallback for machines without a supported card.
​
## Migration from previous versions

Version 2026 replaces the single global adjustment stack with a regional mask stack, so presets saved before 2026 no longer load directly and the old Detail Halo control is gone. Sidecar mask files now live in a versioned folder next to the source image instead of the app data directory, which means existing projects will prompt once to relink their masks on first open.

Before upgrading, open Help > Back Up Presets and Settings to write a .tazbackup file to a folder you control. After installing 2026.2, use File > Import Settings to load that backup, then run Tools > Relink Sidecar Masks and point it at your photo root folders. Batch queues and export templates carry over automatically.

## FAQ

### Do regional masks survive a round trip through Photoshop and back?

Yes. When you export to PSD with layers preserved, each region is written as its own layer, and re-importing that PSD rebuilds the mask stack in the Adjust panel.

### How does the AI Analyze pass decide which regions to adjust?

It segments the frame into sky, subject, and foreground, then applies the lighting and color curves based on the lighting profile it detects in each region. You can override any curve per region in the Adjust panel.

### Can I run a batch across mixed raw and JPEG files in one queue?
​
Yes. The export queue accepts any mix of supported formats, and mask presets are applied per file where a matching region is detected.

### Where are presets stored after the 2026 upgrade?

Presets live in the new versioned settings folder under your Windows user profile, and the import step copies any backed up presets into it automatically.

## Notes

Topaz Adjust AI is a product of Topaz Labs. Windows is a trademark of Microsoft Corporation. Camera and file format names are trademarks of their respective owners. This page is an independent release summary and is not affiliated with or endorsed by Topaz Labs.

<!-- m:6f691512e6 -->
