<p align="center"><img src="docs/images/satinbar.png" width="100%" alt="The icon of Satinbar, a satin ribbon laid in an S, beside its name"></p>
<p align="center"><b>A taskbar for Windows 11 that you arrange yourself.</b><br>
It replaces the taskbar, the Start menu, quick settings and Alt+Tab with one small program.</p>
<p align="center"><a href="https://github.com/jamez243/smooth/releases/latest"><b>Download</b></a> · <a href="docs/GUIDE.md">Guide</a> · <a href="FORK.md">What this fork adds</a> · <a href="CHANGELOG.md">Changes</a></p>

![Start and quick settings open above the bar, a dark strip with the weather, meters, pinned apps, the pill, the clock and the model that is loaded](docs/images/desktop.webp)

- **Your order.** Three columns, left, middle and right. Drag things between them, or take them off.
- **One pill** for music, timers, notifications and events. Click it and it opens.
- **Quick settings** with nine boxes, and you choose what each one does.
- **AI if you want it**, from a provider or from a model on your own PC. Nothing is sent until you add one.
- **40 languages**, a dark and a light theme, keyboard control and names for screen readers.
- **One file** written in Rust. No browser engine, no account, no telemetry, no administrator rights.

> **Version 0.7, still young.** Expect rough edges. `satinbar.exe --try` runs it beside your normal taskbar and changes nothing.

## The bar

![The left and the right half of the bar while music plays](docs/images/bar.webp)

<p align="center"><sub>The left half of the bar above, the right half below.</sub></p>

This is one way to set it up: one flat dark strip, meters on the left, apps in the middle, the rest on the right. The other way is a row of separate
glass islands. You can change the height, the spacing, the background, and the colour and icon of most parts.

<img src="docs/images/arrange.webp" width="820" alt="Settings, Bar: three columns named Left, Center and Right, with the parts of the bar in them">

You can add meters for the processor, memory, graphics card, disks and network, folders of apps, tray icons, virtual desktops, and pills of your own that show what
an address or a script says. *Modes* keep a different bar for each thing you do, such as work or games.

The settings of the bar in these pictures are in [pictures.toml](docs/pictures.toml).

## The pill

<table>
<tr>
<td width="50%"><img src="docs/images/home.webp" alt="The panel of the pill: music, timer, stash, to-do list, notifications and a line to ask a model"></td>
<td width="50%"><img src="docs/images/pill-music.webp" alt="The pill with the song that plays">
<img src="docs/images/pill-toast.webp" alt="The pill with a new message">
<img src="docs/images/pill-status.webp" alt="The pill while a dictation program listens"></td>
</tr>
</table>

The pill shows what matters now: a song, a message, a timer, a login code, the next event. Click it for the player, the timer, your notifications, your
to-do list and what you copied last. You choose which of them comes first.

Other programs can [show their status](FORK.md#programs-that-say-what-they-are-doing) there too. [Voice Type](https://github.com/jamez243/voice-type)
uses it to say when it listens.

## Start

<img src="docs/images/start.webp" width="760" alt="Start: all apps on the left, pinned apps and recent files beside them">

Press the Windows key and type: apps, files, settings, sums or the web. Pinned apps and recent files can stand beside the list. You set how
wide that side is, how big its icons are, and how many rows and columns it has.

## Quick settings, mixer and calendar

<table>
<tr>
<td width="33%"><img src="docs/images/quick.webp" alt="Quick settings with nine boxes"></td>
<td width="33%"><img src="docs/images/mixer.webp" alt="The volume mixer with a slider for each app"></td>
<td width="33%"><img src="docs/images/calendar.webp" alt="The calendar with the events of the day"></td>
</tr>
</table>

A box can open a program, a file or an address, switch a light in Home Assistant, mute the microphone, or show the model on this PC. The mixer has a slider for each app.
Brightness works for each screen or for all of them. The calendar can read Google Calendar and other `.ics` addresses.

## What you copied

<img src="docs/images/clips.webp" width="760" alt="The clipboard list with texts, links, a colour and pictures">

<kbd>Win</kbd>+<kbd>V</kbd> opens a list of texts, links, colours, files and pictures. Type to search, and press <kbd>Enter</kbd> to paste. Windows encrypts the list for your account.

## AI, only if you add it

<table>
<tr>
<td width="50%"><img src="docs/images/limits.webp" alt="How much is left of the limits of Claude and Codex"></td>
<td width="50%"><img src="docs/images/local.webp" alt="The models loaded on this PC and the graphics memory they use"></td>
</tr>
</table>

- Chat with a model from the pill, from Start or in a window. It works with OpenAI, Claude, OpenRouter, Gemini and others, or on your PC with Ollama, LM Studio or Unsloth.
- See what a local model takes of the graphics card, and stop it with one click.
- See how much is left of your Claude, Codex, Copilot and other plans, and when they start over.

## Get it

1. Download `satinbar.exe` from the [latest release](https://github.com/jamez243/smooth/releases/latest). It needs Windows 11 on x64.
2. Run it. To look first, run `satinbar.exe --try`.
3. To keep it, choose *Settings → General → Install*, or run `satinbar.exe --install`.

New versions show up in the pill, and one click installs them. Nothing is installed without that click.

To remove it, use *Installed apps* in Windows, or run `satinbar.exe --uninstall`.

Do not install the original Smooth beside it. Both use the same folders, `%LOCALAPPDATA%\Programs\Smooth` and `%LOCALAPPDATA%\Smooth`.

<details>
<summary><b>Windows warns me about the file</b></summary>

The file is not signed, so Windows may warn the first time.

If Microsoft Defender calls it a trojan, first check that you have the published file. In PowerShell:

```
(Get-FileHash .\satinbar.exe -Algorithm SHA256).Hash
```

Compare the result with the sum on the [release page](https://github.com/jamez243/smooth/releases).

- If it differs, do not run the file.
- If it is the same, you can send it to Microsoft as a [suspected false alarm](https://www.microsoft.com/wdsi/filesubmission), with the name Defender gave.
  Names that end in `!ml` come from machine learning, not from a known virus, but only Microsoft can take the detection back.

Please leave Defender switched on.

</details>

<details>
<summary><b>Build it yourself</b></summary>

Install [Rust](https://rustup.rs) and the Visual Studio C++ build tools, then run `cargo build --release`. The program is `target\release\smooth.exe`.
[docs/DESIGN.md](docs/DESIGN.md) explains how it works, and [CONTRIBUTING.md](CONTRIBUTING.md) how to change it.

</details>

## Your taskbar always comes back

- Satinbar writes down how your taskbar was before it hides it.
- A second, tiny process waits. If Satinbar quits, crashes or is killed, that one brings the taskbar back.
- Satinbar changes no system file and puts nothing into other programs.
- If all else fails, run `satinbar.exe --restore`.

## Privacy

There is no telemetry and no account. A few times a day Satinbar asks GitHub for a new version, and you can switch that off in *Settings → About*.
The rest uses the network only after you set it up:

| | What is sent, and where |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/jamez243/smooth/releases) |
| AI models | what you ask, to the provider you add |
| Home Assistant | your key and the thing you switch, to the address you enter |
| Weather and air | what you type to find your town, then its coordinates, or roughly where you are if you choose that, to [Open-Meteo](https://open-meteo.com) |
| Calendars | a request to each `.ics` address you add |
| GitHub activity | a request for your public page, once you enter a user name |
| Lyrics | title and artist of each song, to [LRCLIB](https://lrclib.net) |
| AI plan limits | a request to each address you add. If you allow it, Claude Code and Codex ask their own makers |

A taskbar sees more than most programs, such as keys and notifications. The guide says [what it reads on your computer](docs/GUIDE.md#what-it-reads-on-your-computer) and why.

## Based on Smooth

Satinbar is a fork of [Smooth](https://github.com/fursonek/smooth) by [fursonek](https://github.com/fursonek), version 0.7.1. Most of what you see here began there. Thank you!

This fork has been changed since December 2026, and was itself called Smooth until then. [FORK.md](FORK.md) lists what it adds. It leaves out the upright bar of 0.7.0.
Each night it takes in new versions of the original, unless both changed the same lines. Faults in Satinbar are ours, so please [report them here](https://github.com/jamez243/smooth/issues).

## Licence

Satinbar is free software under the [GNU GPL, version 3](LICENSE), like Smooth. The crates `motion`, `shapes` and `compose` can also be used under MIT or Apache 2.0.
Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Satinbar is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft. The people, messages and events in the pictures are made up.
