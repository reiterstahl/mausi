<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="arte/mausi-animado-fondo-oscuro.svg">
  <img src="arte/mausi-animado.svg" width="360" alt="Mausi">
</picture>

**Go straight across. Come out straight across.**

A tiny Windows app with one obsession: your cursor moves from one monitor to the next *at the same height*.

[![Rust](https://img.shields.io/badge/Rust-2024-FF4F2E?style=flat-square&labelColor=343840&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Windows 10 or later](https://img.shields.io/badge/Windows-10%20%7C%2011-FF4F2E?style=flat-square&labelColor=343840)](https://github.com/reiterstahl/mausi/releases/latest)
[![Win32](https://img.shields.io/badge/API-Win32-FF4F2E?style=flat-square&labelColor=343840)](https://github.com/microsoft/windows-rs)
[![Direct2D](https://img.shields.io/badge/Graphics-Direct2D-FF4F2E?style=flat-square&labelColor=343840)](https://learn.microsoft.com/windows/win32/direct2d/direct2d-portal)
[![Latest release](https://img.shields.io/github/v/release/reiterstahl/mausi?style=flat-square&label=Release&color=FF4F2E&labelColor=343840)](https://github.com/reiterstahl/mausi/releases/latest)
[![License GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-FF4F2E?style=flat-square&labelColor=343840)](LICENSE)

Sibling of **[Zas](https://github.com/reiterstahl/zas)**, the image viewer, and **[Pidi](https://github.com/reiterstahl/pidi)**, the PDF reader.

<a href="https://apps.microsoft.com/detail/9PMVHH9ML7RH">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://get.microsoft.com/images/en-us%20light.svg">
    <img src="https://get.microsoft.com/images/en-us%20dark.svg" width="180" alt="Download from the Microsoft Store">
  </picture>
</a>

**[⬇ Download Mausi 1.0.0 for Windows (470 KB)](https://github.com/reiterstahl/mausi/releases/download/v1.0.0/Instalar-Mausi-1.0.0.exe)**

Or [just `mausi.exe`](https://github.com/reiterstahl/mausi/releases/download/v1.0.0/mausi.exe), with nothing to install.

[All versions](https://github.com/reiterstahl/mausi/releases)

**English** · [Español](README.es.md)

</div>

![Left, Windows: the cursor crosses from one monitor to the other and comes out 52 mm lower. Right, Mausi: it crosses in a straight line](docs/img/cruce.svg)

<div align="center"><sub>To scale: a 27″ monitor in portrait and a 31.5″ one in landscape, both 4K, lined up in Windows at the landscape monitor's bottom corner.</sub></div>

## The problem

You move the mouse along the top of one monitor, cross to the one beside it, and the cursor comes out lower. Or higher. And you lose sight of it.

It happens because **Windows arranges monitors in pixels, and a pixel is not the same size on all of them**. On a 31.5″ 4K monitor it is 17% larger than on a 27″ one. Line them up at the bottom and they are off at the top; line them up at the top and they are off at the bottom. No arrangement in Windows fixes the whole edge.

Mausi arranges them in millimeters, the way they sit on your desk.

![Mausi's window, with one monitor in portrait and one in landscape](docs/img/mausi-en.png)

<div align="center"><sub>Two monitors sold as 27″ and 32″. Mausi goes by the real size of the panel.</sub></div>

## The rule

**If it doesn't help you cross straight, it stays out.**

- A single file. The installer is optional, there are no accounts, and there is nothing to set up beyond your screens.
- It sits next to the clock and does nothing until you move the mouse.
- It never goes online.

## How to use it

1. **Open Mausi.** It recognizes your monitors, their resolution and their diagonal. If a diagonal is wrong, correct it.
2. **Drag the screens** until they look like your desk.
3. **Press "Adjust with the guide line".** A line runs across every screen at the height of the mouse. If it breaks between two of them, fix it with <kbd>↑</kbd> and <kbd>↓</kbd> until it runs straight, and save with <kbd>Enter</kbd>.
4. **Check "Start with Windows"** and forget about it.

The version is next to the logo, and in the menu of the icon next to the clock.

## Features

- **Same height along the whole edge**, not just at one point. It also works for monitors stacked one above the other.
- **Real sizes:** it reads the size each monitor reports, and you can correct it by a tenth of an inch.
- **Guide line:** line them up by eye, with no ruler or tape measure. The marks every 5 cm also show whether the diagonals are right.
- **Crosses where Windows won't:** if there is a screen next to it on your desk, you can get there, even if they don't touch at that point in the Windows arrangement.
- **Edges with no screen beside them:** the cursor stays, even if there is another one farther away. That is handy for grabbing a scroll bar. If you prefer, it can jump to the nearest screen. Even then it stops at the corners, so you can flick to the close button; a little farther down, it jumps.
- **Several desks:** it remembers one arrangement for each set of monitors, and another if you rotate one. Plug them in and the right one comes back.
- **Leaves games alone:** if a game confines or hides the cursor, Mausi stays out of it.
- **Touch, pen and remote desktop** work as always.
- **In English or Spanish**, following Windows. Right-click the icon next to the clock to choose the other one.
- **Pause** it from the icon next to the clock, or with <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd>, without touching the mouse.

## What it uses

Measured with 0.5.0 on a Windows 11 PC with a GeForce RTX 4070 Ti SUPER and two 4K monitors:

| | Private memory | Processor |
|---|---:|---:|
| **In the background, mouse still** | **5.4 MB** | **0%** |
| In the background, mouse moving nonstop | 5.4 MB | 0.1% |
| With the window open | 66 MB | |

Nearly all of what the window takes is the graphics card's driver. When you close it, Mausi carries on in a new process that doesn't load the driver, and goes back to 5.4 MB. The old one doesn't leave until the new one confirms it is working.

## Status

**Version 1.0.0**, for 64-bit Windows 10 or later. It has been used on a PC with two 4K monitors, 27″ and 31.5″, and under Wine.

For now:

- **The GitHub download is not code-signed**, so SmartScreen may show a warning: "More info", then "Run anyway". The [Microsoft Store](https://apps.microsoft.com/detail/9PMVHH9ML7RH) version is signed by Microsoft.
- **With an administrator window in front**, such as Task Manager, the cursor crosses the way it always did: Windows doesn't show the mouse to ordinary programs. Running Mausi as administrator too avoids it.

**To update it,** there is nothing to do if it came from the Microsoft Store: the Store takes care of it. Otherwise, run the new installer: it closes Mausi, replaces it and opens it again. If you use the loose file, exit from the icon and replace it. Your arrangement is kept either way.

**To remove it,** use Windows Settings, under Apps. If you use the loose file, uncheck "Start with Windows", exit from the icon, and delete `mausi.exe` and the `%APPDATA%\Centeran\Mausi` folder.

**How does it compare to LittleBigMouse,** the best-known program for this? [Here is what each one does, and how much it takes](docs/comparison.md).

**Coming from Mouser?** It's this same program: that was its name up to 0.6.0. The Mausi installer uninstalls Mouser and keeps your arrangement and your startup setting. If you use the loose file, open `mausi.exe` once, and then you can delete `mouser.exe`.

[The other Mouser](https://github.com/TomBadash/Mouser), which sets up the buttons on Logitech mice, is a different program. Mausi leaves it alone.

## Controls

| Action | Keyboard | Mouse |
|---|---|---|
| Choose another screen | <kbd>Tab</kbd> | Click |
| Move it | <kbd>←</kbd> <kbd>→</kbd> <kbd>↑</kbd> <kbd>↓</kbd>, 1 mm at a time | Drag it, or use the arrow buttons |
| Move it 1 cm at a time | <kbd>Shift</kbd>+arrows | |
| Change the diagonal | Type the number, then <kbd>Enter</kbd> | <kbd>−</kbd> and <kbd>+</kbd> buttons |
| Hide the window | <kbd>Esc</kbd> | Close it |
| Open it again | | Click the icon next to the clock |
| Pause and resume, from any program | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd> | Right-click the icon |
| Start with Windows, change the language or exit | | Right-click the icon |

**In the guide line:**

| Action | Keyboard | Mouse |
|---|---|---|
| Choose the height to look at | | Move it |
| Shift the chosen screen's line by 1 mm | <kbd>↑</kbd> <kbd>↓</kbd> | Wheel |
| Shift it by 0.2 mm | <kbd>Shift</kbd>+<kbd>↑</kbd> <kbd>↓</kbd> | <kbd>Shift</kbd>+wheel |
| Choose another screen | <kbd>Tab</kbd> | |
| Save / cancel | <kbd>Enter</kbd> / <kbd>Esc</kbd> | |

## How it works

1. **Everything becomes millimeters.** Resolution and diagonal give the size of a pixel on each monitor. The arrangement stores where each one sits on your desk.
2. **It sees every movement before Windows does.** If the cursor stays on the same monitor, it touches nothing.
3. **If it is about to cross, it works out where to.** It finds which screen is on that side at that height and puts the cursor at the matching point, keeping its momentum.
4. **The mouse never waits.** This runs on its own thread, apart from the window, and never reads from disk.
5. **When paused, or with a single monitor, it stops looking.** The hook is removed altogether.
6. **It hooks in again** when you unlock the session, wake the computer or change monitors. Every 10 seconds it also checks that Windows hasn't unhooked it. If it can't work, it says so and keeps trying.

## Security and privacy

- It sees mouse movements because it needs them to correct them. It doesn't store them or send them anywhere.
- **It doesn't watch the keyboard**, except for the keys you press in its own window. For the pause shortcut, Windows is the one that tells it.
- It makes no connections, not even to look for new versions.
- It doesn't ask for administrator rights.
- **You can check where it comes from:** GitHub builds the `.exe` from this code and keeps a public record, and the same code always gives the same file. [How to check](SECURITY.md#checking-a-download).
- The libraries it draws with are loaded only from the Windows folder, not from wherever you keep Mausi.
- All it writes is `%APPDATA%\Centeran\Mausi\mausi.ini`, a text file you can read, and the startup entry if you turn it on. The installer adds the program's folder, its Start menu shortcut and its entry in Apps, and removes them all when you uninstall.

Found a security problem? [Tell us in private](SECURITY.md).

## How we test it

Every change goes through [these tests on GitHub](https://github.com/reiterstahl/mausi/actions/workflows/pruebas.yml), under Wine and on real Windows.

The test sets up two virtual 4K monitors, a 27″ one in portrait and a 31.5″ one in landscape. It moves the mouse between them at 25 heights, both ways, and measures where it comes out:

| 50 crossings | At a different height | Worst difference |
|---|---:|---:|
| Mausi paused | 42 | 85 mm |
| **Mausi active** | **0** | **0.08 mm** |

| Test | What it checks | Result |
|---|---|---|
| Sizes | The size it works out for two ASUS monitors, against the maker's own figures | Matches, within 0.3% |
| Calculations | Crossing in all four directions, corners, sudden movements, three monitors, wrongly reported sizes, a damaged settings file | Pass |
| Random desks | 3,000 of them, with two to five screens of different sizes: it always crosses straight, never jumps a gap, and no screen is out of reach | Pass |
| Deliberate failures | Windows refuses the hook or removes it without notice, settings can't be saved, the replacement process doesn't start | Recovers, under Wine |
| With the button held | The same 50 crossings, as when dragging a window | Pass under Wine |
| Jumping and corners | Three flicks to the close button of the portrait monitor, then moving down while pushing towards the other | Pass under Wine: it stays on the button, and jumps farther down |
| Confined cursor | A program confines it to one monitor, as games do, and Mausi respects it | Pass under Wine. Real games still to be tested |
| Languages | It changes from the menu, is remembered, and the diagonal takes a point or a comma | Pass under Wine |
| Session | Pausing and resuming very fast, and unlocking with the guide line open | Pass under Wine |
| Unplugged monitor | When it comes back, so does its arrangement | Pass under Wine |
| Like a person | Types diagonals, drags screens, uses the guide line, saves and cancels, hides the window and opens it again | Pass under Wine |
| Closing and reopening the window | A single Mausi stays in the background, with the same arrangement | Pass under Wine and on Windows |
| Installer | Replaces 0.4.0 and 0.6.0, from when it was called Mouser, updates with Mausi open, uninstalls without leaving anything behind, and doesn't touch the other Mouser | Pass on Windows |
| Real Windows | The 50 crossings between two 4K monitors, 27″ and 31.5″ | Pass. Worst difference: 0.09 mm |

## Technology

| Technology | What it does here |
|---|---|
| [Rust](https://www.rust-lang.org) | The whole program, compiled to native code with no runtime or UI framework |
| [windows-rs](https://github.com/microsoft/windows-rs) | Direct access to the Windows API |
| Win32 | Window, icon and mouse hook |
| Direct2D and DirectWrite | Drawing the window and the guide line |
| EDID | The data sheet where each monitor reports its model and size |
| Docker, MinGW-w64, Wine and Xorg | Building and testing for Windows from Linux |

## Project layout

| File or folder | Contents |
|---|---|
| `src/geometria.rs` | The desk in millimeters, and where the cursor goes when it crosses |
| `src/gancho.rs` | Watches the mouse and corrects the crossings |
| `src/edid.rs`, `src/monitores.rs` | Which monitors there are and how big they are |
| `src/config.rs` | What Mausi remembers |
| `src/idioma.rs` | Every text, in Spanish and in English |
| `src/ventana.rs`, `src/vistas.rs`, `src/pintura.rs` | Window, guide line and tray icon |
| `src/marca.rs`, `arte` | Logo and animation |
| `examples/probar.rs` | Moves the mouse and measures where it comes out, with its own math rather than Mausi's |
| `instalador` | The installer, made with NSIS |
| `tienda`, `src/paquete.rs` | The Microsoft Store package. [How it is built](docs/tienda.md) (in Spanish) |
| `tools` | Building, testing, icons and the drawing above |

The code and its comments are written in Spanish.

## Build

You only need Linux and Docker:

```bash
tools/compilar.sh          # tests, lints and builds; leaves mausi.exe, its installer and the licenses in dist/
tools/probar.sh            # uses it under Wine with two virtual monitors; saves screenshots in .cache/humo
tools/probar.sh cruces     # just one part: cruces, ventana, sistema, aspecto, idiomas, sesion, relevo, fallas, rechazo, sordo or disco
```

## License

Mausi is free software under the [GPL-3.0](LICENSE): you can use, study, share and modify it. If you distribute your own version, you must share its source code under the same license.

Every release includes `LICENCIAS.txt`, with the licenses of the libraries it uses.
