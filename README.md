<h1 align="center">Special K Mod - Rendering, HDR and Frame Pacing Toolkit on Windows 10/11</h1>

<p align="center"><i>Special K Mod is a render-layer modding framework for DirectX 11, DirectX 12 and OpenGL games on Windows 10/11. It bundles HDR calibration, frame pacing correction, texture injection and latency instrumentation into a single injectable DLL. This page documents configuration paths, key settings, CLI flags and fixes for the issues admins and power users hit most often.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Special K Mod on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rashidfreitas.github.io/special-k-mod/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Special K Mod attaches to a running game process through a DLL injection layer and exposes control over swapchain presentation, color output and frame timing. It runs alongside Steam, Epic, GOG and standalone executables without altering game files.

### What It Does

Intercepts present and buffer calls to retarget HDR luminance, cap and smooth frame delivery, inject replacement textures and surface frame-time statistics in an overlay. Changes apply per title through an INI profile.

### Who It Is For

Players and testers chasing stutter in demanding titles (Elden Ring, Final Fantasy, Cyberpunk 2077), HDR users calibrating on OLED or mini-LED panels, and modders swapping texture packs without unpacking game archives.

### What Ships in the Build

A 32-bit and 64-bit injector, the core `SpecialK64.dll` / `SpecialK32.dll`, a global config directory, per-game profiles, a texture mod manager and a standalone diagnostic CLI.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4-core x64 | 8-core x64 |
| RAM | 8 GB | 16 GB |
| GPU / display | DirectX 11 capable, SDR | DirectX 12 capable, HDR10 display with 1000-nit peak |
| Storage | 300 MB for binaries and profiles | 2 GB for texture injection cache |
| Render API | DXGI swapchain (DX11 / DX12) | DXGI with flip-model presentation for HDR and VRR |

## Key Features

* **HDR Remaster** , remaps SDR output into scRGB HDR with per-game luminance and midpoint calibration.
* **Frame Pacing Control** , caps and smooths present intervals to remove micro-stutter on VRR and fixed-refresh panels.
* **Texture Injection** , loads replacement DDS textures from the profile folder at runtime without repacking game files.
* **Latency Instrumentation** , shows input-to-photon latency and GPU busy-time in the on-screen overlay.
* **Render Target Overrides** , forces resolution scale and sharpening on games that expose no native option.
* **Shader Override** , disables or replaces individual pixel and vertex shaders for debugging and visual fixes.
* **Per-Game Profiles** , stores independent settings for every detected executable under its own INI file.
* **Global Injection Daemon** , keeps a background service ready to attach when a whitelisted game launches.

## Configuration

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\SpecialK\` | Global install root, core DLLs and the injection service |
| `%PROGRAMDATA%\SpecialK\Profiles\` | Per-game INI profiles keyed by executable name |
| `%LOCALAPPDATA%\SpecialK\` | Local caches for texture injection and shader dumps |
| `%LOCALAPPDATA%\SpecialK\Logs\` | Log output and crash dumps per session |
| `%APPDATA%\SpecialK\` | User overrides and global keybind configuration |

| Setting | Default | Notes |
|---------|---------|-------|
| `GlobalInjection` | Off | Enables the daemon to auto-attach to whitelisted games |
| `EnableHDR` | Off | Turns on scRGB HDR remaster for the active profile |
| `HDRLuminance` | 1000.0 | Peak display nits, set to match panel spec |
| `FramePacing` | Auto | Off, Auto or a fixed cap in microseconds |
| `LogLevel` | Warning | Raise to Info or Debug when collecting diagnostics |
| `ToggleOverlay` | Ctrl+Shift+O | Global overlay keybind, editable in the global INI |
| `UpdateChannel` | Stable | Stable or PreRelease for newer builds |

## Engine Comparison

| Engine / API path | Best for | Overlay CPU cost | HDR support | Texture injection |
|-------------------|----------|------------------|-------------|-------------------|
| DirectX 11 (DXGI) | Legacy titles and older JRPGs | 0.4 to 1.2% | Full scRGB | Yes |
| DirectX 12 (DXGI flip) | Modern AAA with VRR | 0.6 to 1.5% | Full, needs flip model | Yes |
| DirectX 12 (exclusive fullscreen) | Forced-fullscreen compatibility | 0.5 to 1.3% | Limited, SDR only | Partial |
| OpenGL (WGL) | Older id Tech and indie builds | 0.3 to 0.9% | None | No |
| Vulkan via DXVK layer | Wrapped DX9 to DX11 titles | 1.0 to 2.2% | Inherited from DXGI | Yes |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Toggle overlay | `Ctrl+Shift+O` |
| Open config center | `Ctrl+Shift+Backspace` |
| Reload active profile | `Ctrl+Shift+F10` |
| Toggle HDR remaster | `Ctrl+Shift+H` |
| Cycle frame-pacing preset | `Ctrl+Shift+F` |
| Capture screenshot to profile folder | `Ctrl+Shift+S` |
| Dump frame-time graph to CSV | `Ctrl+Shift+D` |
| Force detach from process | `Ctrl+Shift+End` |
| Copy current settings summary | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-inject` | `<pid>` | Attach the DLL to a specific process ID |
| `-profile` | `<name>` | Load a named profile instead of auto-detect |
| `-hdr` | `on` \| `off` | Force the HDR remaster state for the session |
| `-pace` | `<microseconds>` | Override frame pacing cap in microseconds |
| `-log` | `debug` \| `info` \| `warn` | Set log verbosity for this run |
| `-dump-shaders` | none | Write compiled shaders to the log folder |
| `-no-overlay` | none | Disable the overlay entirely |
| `-elevate` | none | Request UAC elevation before injecting |

```bash
SpecialK.exe -inject 48212 -profile "eldenring" -hdr on -pace 16667 -log info
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Injection succeeded and session ended cleanly |
| `1` | Target process not found or already exited |
| `2` | DLL architecture mismatch (32-bit vs 64-bit) |
| `3` | Injection blocked by anti-cheat or protected process |
| `4` | Invalid profile name or malformed INI |

## Troubleshooting

### Overlay Does Not Appear After Injection

The injector reports success but no overlay renders over the game.

1. Confirm the game is running in windowed or borderless mode; exclusive fullscreen can hide the swapchain hook.
2. Check `LogLevel` is set to `Info` and inspect the newest log under `%LOCALAPPDATA%\SpecialK\Logs\`.
3. Add the executable to your GPU vendor overlay blocklist to rule out a conflicting hook.
4. Run the injector with `-elevate` if the game runs as administrator.
5. Try `-no-overlay` off explicitly and reload the profile with `Ctrl+Shift+F10`.

### HDR Looks Washed Out or Oversaturated

HDR remaster activates but colors look wrong on the display.

1. Set `HDRLuminance` to the true peak nits of your panel, not the cable or HDMI spec maximum.
2. Enable Windows HDR in display settings before launching the game.
3. Verify the game uses a flip-model swapchain, since exclusive fullscreen falls back to SDR.
4. Toggle remaster off and on with `Ctrl+Shift+H` after the first frame presents.
5. Recalibrate the midpoint value in the per-game INI if only shadows are crushed.

### Frame Pacing Cap Has No Effect

The frame limiter is configured but frame times remain uncapped.

1. Confirm V-Sync is set to Off or Driver-Controlled inside the game.
2. Check the game is not forcing its own limiter through engine config.
3. Set `FramePacing` to a fixed microsecond value rather than `Auto`.
4. Disable external limiter tools such as RTSS for the same executable.
5. Reload the profile and re-check the frame-time graph with `Ctrl+Shift+D`.

### Texture Injection Fails to Load Replacements

Textures are placed in the profile folder but the game shows originals.

1. Match the DDS format and dimensions the engine expects, or the loader will skip the file.
2. Confirm the profile directory name matches the executable name exactly.
3. Clear the local texture cache under `%LOCALAPPDATA%\SpecialK\` and relaunch.
4. Check the log for checksum or format rejections at `Debug` level.
5. Restart the injection daemon so the new profile directory is picked up.

## FAQ

### Why does injection fail with exit code 3 on some multiplayer titles?

Exit code 3 means the target is a protected process or an active anti-cheat has blocked the DLL load. Special K Mod does not bypass anti-cheat; use it only in single-player sessions or offline modes for those titles.

### Can I keep different HDR settings for each game?

Yes. Every detected executable gets its own INI under `%PROGRAMDATA%\SpecialK\Profiles\`, so `HDRLuminance`, `FramePacing` and keybinds can differ per title without touching the global config.

### Does the overlay itself cost frame rate?

The overlay render cost depends on the engine path in the Engine Comparison table, typically 0.3 to 2.2% CPU overhead. Disable it with `-no-overlay` or the overlay keybind when benchmarking raw GPU performance.

## Notes

Special K Mod is an independent project and is not affiliated with Microsoft, Sony, FromSoftware or Square Enix. Game titles and engine names are trademarks of their respective owners. Configuration paths and defaults reflect current Windows 10/11 builds.