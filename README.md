<h1 align="center">Voicefi AI Pro - AI Voiceover and Voice Cloning Studio on Windows 10/11</h1>

<p align="center"><i>Voicefi AI Pro renders neural text-to-speech, custom voice clones, and mastered audio exports on Windows 10 and 11. This page documents the local engine presets, CLI helper, shortcuts, and fault isolation steps that power users and IT admins need before rolling it out.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Voicefi AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rohit-nguyen-12.github.io/voicefi-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Voicefi AI Pro is a desktop rendering application that converts scripts into finished voice tracks and exports them as WAV, MP3, or FLAC for video, podcast, and slide workflows. Everything below describes the shipping Windows build, its on-disk layout, and its automation surface.

### What It Does

The app takes pasted or imported text, splits it into segments, and renders each segment through a selectable neural TTS engine. Rendered segments are stitched, normalized, and exported with optional loudness targeting. Voice cloning enrolls a short reference sample into a local speaker profile that can be reused across projects.

### Who It Is For

Podcast editors, e-learning authors, video producers, and accessibility teams who need repeatable voiceover output without a cloud round trip. Admins use the CLI and config paths to provision machines and preload shared voice profiles.

### What Ships in the Build

The installer deploys the main GUI binary, a headless render helper (`voicefi-cli.exe`), the offline engine pack, and default voice profiles. Optional online engines are downloaded on first selection and cached under the local app data folder.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4 cores, AVX2 | 8 cores, AVX-512 |
| RAM | 8 GB | 16 GB or more |
| GPU / display | DirectX 11 GPU, 1280x720 | DirectX 12 GPU with 6 GB VRAM, 1920x1080 |
| Storage | 6 GB free | 20 GB free on SSD |
| Voice cloning | 3 s reference sample, 16 kHz mono | 10 s reference sample, 24 kHz mono, low noise floor |

## Key Features

* **Neural TTS rendering** , converts text to speech with per-segment engine and voice selection.
* **Voice cloning enrollment** , builds a reusable speaker profile from a short reference clip.
* **Batch queue processing** , renders multiple scripts or documents in one unattended run.
* **Loudness normalization** , applies EBU R128 targets and true-peak limiting on export.
* **Timeline segment editor** , lets you reorder, retime, and re-render individual segments.
* **Project presets** , stores engine, voice, and export settings as reusable profiles.
* **Headless CLI helper** , drives rendering and profile management from scripts.
* **Session recovery** , restores the last open project and unsaved segment edits after a crash.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\Voicefi\config.json` | Per-user settings, engine defaults, and UI state |
| `%LOCALAPPDATA%\Voicefi\cache\engines` | Downloaded engine packs and model shards |
| `%APPDATA%\Voicefi\projects` | Project files, segment timelines, and render history |
| `%APPDATA%\Voicefi\voices` | Enrolled speaker profiles and reference samples |
| `%PROGRAMDATA%\Voicefi\presets` | Machine-wide export presets pushed by administrators |
| `%LOCALAPPDATA%\Voicefi\logs` | Rolling render and diagnostic logs |

| Setting | Default | Notes |
| --- | --- | --- |
| Render engine | Offline Neural A | Switchable per project; online engines download on first use |
| Export format | WAV 48 kHz | Also supports MP3 320 kbps and FLAC |
| Loudness target | -16 LUFS | Applies on export; -14 and -19 presets available |
| Auto-start with Windows | Off | Toggle in Settings, Startup panel |
| Update channel | Stable | Stable or Beta |
| Log level | Info | Debug and Trace available; resets on restart |
| Telemetry | Off | Local diagnostics only when disabled |

## Engine Comparison

| Engine | Type | Typical render speed | CPU load | When to pick |
| --- | --- | --- | --- | --- |
| Offline Neural A | Local, lightweight | ~1.5x realtime | 30-45% | Fast drafts and short clips on modest hardware |
| Offline Neural B | Local, high fidelity | ~0.8x realtime | 55-70% | Final masters where natural prosody matters |
| GPU Accelerated | Local, CUDA/DX12 | ~3.5x realtime | 20% CPU, 4 GB VRAM | Long scripts on machines with a discrete GPU |
| Voice Clone Engine | Local, speaker-adapted | ~1x realtime | 45-60% | Reusing an enrolled speaker across episodes |
| Online Neural | Cloud | varies with network | under 10% | Occasional renders when a specific online voice is required |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New project | Ctrl+N |
| Open project | Ctrl+O |
| Save project | Ctrl+S |
| Import script | Ctrl+I |
| Render selected segment | Ctrl+R |
| Render full project | Ctrl+Shift+R |
| Add segment at cursor | Ctrl+Enter |
| Toggle play / pause preview | Space |
| Export finished audio | Ctrl+E |
| Open settings | Ctrl+, |
| Copy last export path to clipboard | Ctrl+Shift+C |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--input` | file path | Script or document to render |
| `--voice` | profile name or ID | Selects a voice or enrolled clone |
| `--engine` | engine ID | Forces a specific render engine |
| `--format` | wav, mp3, flac | Sets output container |
| `--lufs` | number | Overrides the loudness target on export |
| `--out` | folder path | Destination directory for rendered audio |
| `--enroll` | sample path | Creates a new voice profile from a reference clip |
| `--quiet` | none | Suppresses progress output for scripted runs |

```
voicefi-cli.exe --input script.txt --voice narrator-02 --engine gpu-accelerated --format mp3 --lufs -16 --out "D:\renders"
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Render completed successfully |
| 1 | Invalid argument or missing input file |
| 2 | Engine unavailable or model pack not downloaded |
| 3 | Voice profile missing or not enrolled |
| 4 | Output path not writable |

## Troubleshooting

### Render stalls at segment 1

The render process hangs before audio output appears, usually after an engine switch.

1. Open Settings and confirm the selected engine pack shows as downloaded.
2. Delete the engine cache folder under `%LOCALAPPDATA%\Voicefi\cache\engines`.
3. Relaunch Voicefi AI Pro and let the engine pack re-download.
4. Switch to Offline Neural A to confirm the pipeline works, then retry the GPU engine.

### Voice clone sounds distorted

Enrolled voices render with artifacts, clipping, or a metallic tone.

1. Check the reference sample is 16 kHz mono or better and has no background music.
2. Re-enroll the voice using a 10 s clean clip recorded in a quiet room.
3. Lower the loudness target to -19 LUFS and re-render.
4. Select Offline Neural B for the clone and compare output.

### Export fails with code 4

Rendering finishes but the file is not written to the chosen folder.

1. Confirm the destination folder exists and is not read-only.
2. Move the export target off a network share and onto a local drive.
3. Check antivirus controlled folder access is not blocking `voicefi-cli.exe`.
4. Re-run the export from Settings, Advanced, Reset export paths.

### CLI returns exit code 2

The helper cannot locate the requested engine or model pack.

1. Run `voicefi-cli.exe --engine list` to confirm the engine ID spelling.
2. Launch the GUI once to trigger the pack download for that engine.
3. Verify `%LOCALAPPDATA%\Voicefi\cache\engines` contains the expected folders.
4. Retry with `--engine offline-neural-a` to isolate a GPU-specific fault.

## FAQ

### Can Voicefi AI Pro render without an internet connection?

Yes. Offline Neural A and B plus the clone engine run entirely local once their packs are downloaded. The online engine is the only component that needs a network connection.

### Where are cloned voice profiles stored on disk?

Enrolled profiles live in `%APPDATA%\Voicefi\voices`. Each profile folder holds the reference sample and its adaptation weights, so profiles can be copied between machines during provisioning.

### Does the CLI share settings with the desktop app?

Yes. `voicefi-cli.exe` reads the same `config.json` and preset folders as the GUI, so engine and loudness defaults set in the app apply to scripted renders.

## Notes

Voicefi AI Pro is a commercial desktop application. Engine names, voice models, and vendor marks referenced here belong to their respective owners and are used for identification only.