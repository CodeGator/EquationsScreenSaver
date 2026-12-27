# EquationsScreenSaver

A screen saver for Windows, written in Rust: mathematics drawn in glowing lines on the dark.
An equation fades in, and beneath it a picture of what it means moves, with each term in the same
color as the part it stands for. A short explanation sits at the bottom. The page then fades out,
and the next one arrives. The show is on the main monitor, and the others stay black.

<p align="center">
  <a href="https://github.com/CodeGator/EquationsScreenSaver/actions/workflows/check.yml?query=branch%3Amain"><img alt="Check status" src="https://img.shields.io/github/actions/workflow/status/CodeGator/EquationsScreenSaver/check.yml?branch=main&style=flat-square&label=check&labelColor=16222c&logo=github&logoColor=white"></a>
  <a href="https://github.com/CodeGator/EquationsScreenSaver/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CodeGator/EquationsScreenSaver?style=flat-square&label=release&labelColor=16222c&color=fad21e"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-fad21e?style=flat-square&labelColor=16222c"></a>
  <br>
  <img alt="Runs on Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-fad21e?style=flat-square&labelColor=16222c">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-fad21e?style=flat-square&labelColor=16222c&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/CodeGator/EquationsScreenSaver/releases/latest"><img alt="Download EquationsScreenSaver for Windows" height="40" src="https://img.shields.io/badge/Download%20for%20Windows-16222c?style=for-the-badge"></a>
</p>

![A Fourier series, with circles drawing a square wave](docs/images/equations.png)

## Install

Download the `.msi` from the
[latest release](https://github.com/CodeGator/EquationsScreenSaver/releases/latest) and run it,
then choose **EquationsScreenSaver** in Windows' screen saver settings. The
installer is not code-signed, so Windows may warn before running it.

## Build

```powershell
cargo build --release
Copy-Item target\release\EquationsScreenSaver.exe target\release\EquationsScreenSaver.scr
```

Copy `EquationsScreenSaver.scr` somewhere permanent, then right click it and choose
**Install**. Windows runs the file from where it is.

To build the installer (`.msi`), run `tools\build-installer.ps1`. It needs the WiX Toolset v5.

## Switches

| Switch | Does |
| --- | --- |
| `/s` | Run full screen |
| `/p <handle>` | Draw in the preview box |
| `/c` or none | Show the settings |
| `/shot <seconds> <file.png> [width height [equation]]` | Save one moment as a picture, to look at a change |

## The equations

Each has its turn, in a shuffled order, before any comes round again.

| Equation | Picture | `/shot` name |
| --- | --- | --- |
| Euler's formula | A point going round a circle draws the cosine and sine | `euler` |
| Fourier series of a square wave | Circles on circles trace the wave | `fourier` |
| The Pythagorean theorem | Four triangles slide to prove it | `pythagoras` |
| The area under a curve | Ever thinner rectangles | `integral` |
| The normal distribution | Balls falling through pegs | `normal` |
| Buffon's needle | Dropped needles estimate pi | `buffon` |
| The golden ratio | A spiral through Fibonacci squares | `golden` |
| The Lorenz system | Two paths that part ways | `lorenz` |
| The logistic map | The bifurcation diagram fills in | `logistic` |
| The Mandelbrot set | The set, and one point's orbit | `mandelbrot` |
| Kepler's second law | A planet sweeps equal areas | `kepler` |
| The wave equation | A plucked string | `wave` |
| The Schrödinger equation | A particle meets a barrier | `schrodinger` |

## Where things are

| Path | Holds |
| --- | --- |
| `src/equations/` | Each equation and its picture |
| `src/math.rs` | Typesetting |
| `src/glyphs.rs` | The lettering |
| `src/canvas.rs` | Lines, fills and lettering on the page |
| `src/show.rs` | Order and timing |
| `src/scene.rs`, `src/glow.wgsl` | Drawing |
| `src/bloom.rs`, `src/bloom.wgsl`, `src/finish.wgsl` | The glow |
| `src/gpu.rs` | The graphics device |
| `src/saver.rs` | Windows, timer and input |
| `src/shot.rs` | `/shot` |
| `src/solo.rs` | Keeps CodeGator screen savers from running on top of one another |
| `src/host.rs` | Whether the computer is on its battery |
| `src/settings.rs` | The Settings dialog |
| `src/options.rs` | Settings stored in the registry |
| `src/about.rs` | The About window |
| `assets/` | The About icon |

The lettering is drawn with Cambria Math, which comes with Windows.

## Settings

| Setting | Does |
| --- | --- |
| Quality | Low, Medium or High. Choose a lower one if it stutters or the computer runs hot |
| Each Equation | 15, 25 or 40 seconds |
| Go Dark After | 15 minutes, 30 minutes, 1 hour, or never, to protect the display |
| Activity | From 1, calm, to 5, lively: how fast the pictures move |
| Show names and captions | The explanation under each picture |
| Dim and slow down on battery | Dimmer, and half as much work, while unplugged |

<img alt="The Settings window" src="docs/images/settings.png" width="304">

## Battery

With **Dim and slow down on battery**, the screen saver is dimmer, coarser and draws half as often
while the computer is unplugged.

## License

MIT; see [LICENSE](LICENSE).

Copyright (c) 2026 CodeGator
