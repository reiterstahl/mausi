# Mausi and LittleBigMouse

**English** · [Español](comparacion.md)

[LittleBigMouse](https://github.com/mgth/LittleBigMouse) and Mausi solve the same problem: making the cursor cross between monitors at its real height, not wherever the pixels put it. Both are free and open source, under the GPL-3.0 license.

LittleBigMouse has been around since 2015 and far more people use it. Mausi was born in December 2026 and does one thing. We make Mausi and we wrote this comparison, so it also covers what the other one does better and what we did not measure.

## Which one to choose

- **Mausi**, if you want the cursor to cross straight and then forget about it.
- **LittleBigMouse**, if you also want border resistance, wrapping from the last screen to the first, excluding programs, or controlling your monitors' brightness and color, or if you use Linux.

The 0.5.0 we measured was still called Mouser: it is this same program, before the name change.

## What each one does

| | Mausi 0.5.0 | LittleBigMouse 5.6.0 |
|---|---|---|
| Crossing at the same physical height | Yes | Yes |
| Arranging by dragging, using the size each monitor reports | Yes | Yes |
| Correcting the size by hand | The diagonal | Width, height and borders |
| Help with lining up | A guide line that runs across the screens | Rulers along the edges of each screen |
| Remembering the arrangement of each set of monitors | Yes | Yes |
| Games | Steps aside if they confine or hide the cursor | A list of excluded programs |
| Keyboard shortcut | Pauses and resumes | A rescue shortcut: you hold it down, and you can change it |
| With an administrator window in front | Only if it runs as administrator | The same, with an option to always start that way |
| Border resistance, by sections | No | Yes |
| Wrapping from the last screen to the first | No | Yes |
| Monitor brightness and color | No | Yes |
| Linux | No | Yes, experimental |
| Interface languages | Spanish and English | English |

## How much they take

Measured on December 30, 2026 on the same machine, one of GitHub's running Windows Server 2025, over three rounds.

| | Mausi 0.5.0 | LittleBigMouse 5.6.0 |
|---|---:|---:|
| Download | 0.5 MB | 26.7 MB |
| Installed | 4 files, 0.7 MB | 152 files, 87 MB |
| Also needs | Nothing | .NET 10 |
| Memory with the window open | 11 MB | 156 to 164 MB |
| Memory with the window closed | 1.9 MB | 157 to 162 MB |

This is private memory. **LittleBigMouse's engine is as light as Mausi: 1.7 MB.** The rest is its control panel, which has to stay open next to the clock for it to work.

The numbers change with a dedicated graphics card. On our test PC, Mausi takes 5.4 MB in the background and 66 MB with the window open. We did not measure LittleBigMouse there.

With the mouse still, the processor time either one uses is negligible.

## Installation and connections

| | Mausi 0.5.0 | LittleBigMouse 5.6.0 |
|---|---|---|
| Installer | Optional, for your user only | For the whole PC, with administrator rights |
| WinGet | Not yet | Yes |
| Code signing | Only in the Microsoft Store, since 1.0.0 | No |
| Public record that the file comes from the code | Yes | We did not find one |
| Internet connections | None | Looks for new versions on GitHub. You can turn it off |
| Usage statistics | None collected | None collected |

## What we did not compare

- **Crossing accuracy, delay, and processor use while the mouse moves.** The test machine has a single monitor, so there are no crossings to measure. We have no reason to say that one crosses better than the other.
- **Games, three or more monitors, laptops with a dock, and remote desktop.** LittleBigMouse has years of real cases there, and Mausi has almost none.

## If you try both

Don't run them at the same time: both move the cursor. They also come with the same shortcut, <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd>.

## Where this comes from

LittleBigMouse's [code](https://github.com/mgth/LittleBigMouse/tree/v5.6.0), [documentation](https://littlebigmouse.mgth.fr/docs/) and [privacy policy](https://github.com/mgth/LittleBigMouse/blob/master/PRIVACY.md), and Mausi's code.

Is something wrong or out of date? [Let us know](https://github.com/reiterstahl/mausi/issues) and we will fix it.
