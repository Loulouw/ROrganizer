<div align="center">

<img src="resources/icons/icon.png" alt="ROrganizer" width="128" height="128">

# ROrganizer

**Manage your Dofus Unity and Retro accounts from the keyboard. Open-source. No telemetry.**

*Playing up to 8 accounts in parallel? Switch between them with **a single keystroke or mouse click**. No interaction with Dofus, offline by default, no bloat.*

Website: [rorganizer.loulouw-labs.fr](https://rorganizer.loulouw-labs.fr/en/)

[![Site](https://img.shields.io/badge/site-rorganizer.loulouw--labs.fr-97c459?labelColor=1c1c1a)](https://rorganizer.loulouw-labs.fr/en/)
[![Version](https://img.shields.io/github/v/release/Loulouw/ROrganizer?display_name=tag&label=version&color=97c459)](https://github.com/Loulouw/ROrganizer/releases)
[![Downloads](https://img.shields.io/github/downloads/Loulouw/ROrganizer/total?label=downloads&color=97c459)](https://github.com/Loulouw/ROrganizer/releases)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2B%20%C2%B7%20macOS%2011%2B-0078D6)](https://github.com/Loulouw/ROrganizer/releases)
[![Rust](https://img.shields.io/badge/rust-stable-orange?logo=rust)](https://www.rust-lang.org/)
[![Offline by default](https://img.shields.io/badge/offline-by%20default-2ea44f)](#-your-privacy)

<a href="README.md"><img src="resources/flags/fr.svg" height="16" alt="FR"> Français</a> &nbsp;·&nbsp; <img src="resources/flags/en.svg" height="16" alt="EN"> **English** &nbsp;·&nbsp; <a href="README.es.md"><img src="resources/flags/es.svg" height="16" alt="ES"> Español</a>

</div>

---

> ⚠️ **Beware of impostors.** ROrganizer is downloaded **only** from the
> [Releases page of this GitHub repo](https://github.com/Loulouw/ROrganizer/releases),
> as **a single file per system**: a `.exe` for Windows, a `.dmg` for
> macOS. Never inside an archive, never as a script, never from a file
> host or a link shared elsewhere. Any file carrying my name that does
> not match this description did not come from me — see
> [SECURITY.md](SECURITY.md) to verify your download.

## Preview

<div align="center">
  <img src="resources/screenshots/main-dark-en.png" alt="ROrganizer with 4 Dofus accounts detected" width="340">
</div>

## Why ROrganizer?

Inspired by **nAiO Organizer** — a tool well-known in the Dofus
community — but **fully open-source**. For a tool that listens to
your keyboard shortcuts and watches your Dofus windows, that's what
changes everything.

- 🔍 **Public source code**. Anyone can read it and verify there's
  no keylogger, no telemetry, no hidden network connection.
- 🔒 **Verifiable binary**. Every release is built by GitHub from the
  public source, never on a personal machine, with a provenance
  attestation you can check in one command. Nobody else can produce
  one. See [SECURITY.md](SECURITY.md).
- 🛠️ **Future-proof**. If the project stops, anyone can pick it
  up — your tool doesn't die with a single maintainer.

## ✅ Your privacy

> **Offline by default · No data collected · Never touches the game**

- The app **never connects to any server**, unless you accept the
  update check: a single request to GitHub at startup, nothing about
  you is sent, nothing is downloaded. Change it in Settings → About.
- The app **doesn't touch Dofus** at all: it doesn't read it, modify
  it, or send any game command to it. It just listens for your
  shortcuts, brings the right window to the front and, if you ask,
  closes it.
- **No keystrokes are logged**. Shortcuts are matched on the fly and
  immediately forgotten.
- The only file the app writes is **its own settings** (your
  shortcuts, language and theme) in the Windows AppData folder, or in
  `~/Library/Application Support` on Mac.

## ⚡ Performance

<div align="center">
  <img src="resources/screenshots/perf-en.svg" alt="Performance metrics" width="720">
</div>

## Features

- 🔍 **Auto-detects** your accounts as soon as they're running, whether you
  play on **Dofus**, **Dofus Retro** or **Dofus Experimental**
- 🎯 **One shortcut per account**: keyboard key or mouse button
- 🔄 **Cycle through accounts** with a next / previous shortcut
- ✋ **Drag-and-drop** to reorder accounts however you want
- 🌓 **Light or dark theme**, in FR / EN / ES
- 📍 **Quiet, where you want it**: minimized to the system tray or to the
  taskbar (on Mac: the menu bar or the Dock), enabled with one click
- 🗂️ **A tidy taskbar** (Windows): one click puts the Dofus windows in the
  order of your accounts
- 👥 **Character overlay** (Windows and Mac): a small bar above the game
  with each character's head, the current one highlighted. Click a head to
  switch; horizontal or vertical, class heads or initials, shown with
  Dofus or all the time, at the size and place you want
- ✖️ **Close a client**: right-click its head in the overlay or, if you
  turn it on in the settings, its shortcut with Ctrl (or another key).
  Frozen client? Do it again within 5 s to force it closed
- ⚙️ **Set up your way**: shortcuts in Dofus only, window always on top or
  not, position remembered from one launch to the next

## Get started in 3 steps

<div align="center">

| 1️⃣ &nbsp; **Download** | 2️⃣ &nbsp; **Run** | 3️⃣ &nbsp; **Configure** |
|:--|:--|:--|
| Grab the `.exe` (Windows) or the `.dmg` (Mac) from [Releases](https://github.com/Loulouw/ROrganizer/releases). No installer, no dependencies. | Windows: double-click the `.exe`. Mac: open the `.dmg` and drag ROrganizer into Applications. ROrganizer auto-detects any Dofus accounts you've already launched. | Click **"set"** next to an account, then press the key or mouse button you want to bind. |

[![Download ROrganizer](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F_Download_ROrganizer-97c459?style=for-the-badge&labelColor=1c1c1a)](https://github.com/Loulouw/ROrganizer/releases/latest)

</div>

Works on Windows 10 and 11, and on macOS 11 or later (both Apple
Silicon and Intel Macs).

**On Mac, two permissions at first launch:**

1. macOS blocks the app because it isn't signed by Apple (that
   requires a paid subscription). Open **System Settings → Privacy &
   Security**, scroll down to the message about ROrganizer and click
   **"Open Anyway"**. You'll need to do this again for each new
   version you download.
2. ROrganizer shows a banner asking for the **Accessibility**
   permission (on macOS 27.2, the list is called **Device Control and
   Data Access**): without it, it can't see the Dofus windows or catch
   your shortcuts. Click **"Open settings"**, then enable ROrganizer in
   the list macOS opens. The permission is kept from one version to the
   next.

> 💡 **Prefer to build from source?**
> With the `stable-x86_64-pc-windows-msvc` Rust toolchain (via [rustup](https://rustup.rs)):
> ```powershell
> cargo build --release
> .\target\release\rorganizer.exe
> ```
> On Mac, with the `stable` toolchain and Xcode: `cargo build --release`,
> then `./target/release/rorganizer` from a terminal allowed in
> **Accessibility** (**Device Control and Data Access** on macOS 27.2).

## FAQ

**Do I have to configure each account one by one?**
No. ROrganizer **auto-detects** every Dofus account as soon as it
launches, on the regular client as well as **Dofus Retro** and
**Dofus Experimental**. You just bind a shortcut once by clicking
"set" next to each account — it's remembered for next time. Retro
accounts show no class icon: their window title doesn't carry it.

**What does it consume while I'm playing?**
Very little: **~75 MB of RAM on Windows, ~30 MB on Mac, and 0% CPU at
idle**. The app stays silent in the background until you press one of
your shortcuts.

**Could I get banned for using this?**
ROrganizer **does not interact with Dofus**. It doesn't read the
game, doesn't modify it, doesn't send any game command to it. It just
brings a window to the front — exactly like `Alt+Tab` on Windows or
`Cmd+Tab` on Mac — and closes it when you ask, like `Alt+F4` or
`Cmd+Q`, forcing it if the client is frozen. That said, using
third-party tools is at your own risk regarding Ankama's terms of
service.

**Do shortcuts work while I'm in-game?**
Yes. Shortcuts are listened to **at the system level**, so
they work no matter which window is in front (Dofus, your browser,
another app…). If you'd rather have them work in Dofus only, tick the
option in the settings (the gear). On Windows, one caveat: if Dofus
runs as **administrator**, run ROrganizer as administrator too.

**Windows shows a blue warning at first launch, is this normal?**
Yes. ROrganizer isn't signed with a **code-signing certificate**
(which costs around €300/year and isn't justifiable for a free
open-source project). Windows SmartScreen therefore warns about any
executable it doesn't recognize yet. Click **"More info"** then
**"Run anyway"**. To make sure you have the right binary, the full
procedure is in [SECURITY.md](SECURITY.md): comparing the **SHA256**
GitHub shows on the release page, and a **provenance attestation**
you can check in one command from 1.3.0 onwards.

**On Mac, macOS refuses to open the app, is this normal?**
Yes. ROrganizer isn't signed by Apple, which requires a paid developer
subscription. On the first launch of each version you download, open
**System Settings → Privacy & Security**, scroll down to the message
about ROrganizer and click **"Open Anyway"**. ROrganizer then asks for
the **Accessibility** permission (on macOS 27.2: **Device Control and
Data Access**): that's what lets it see the Dofus windows, listen to
your shortcuts and bring the right window to the front. You grant it
once, and it stays valid for later versions.

**My antivirus flags a "trojan", is the app dangerous?**
No, it's a **false positive**. To fire your shortcuts even while Dofus
is in front, ROrganizer has to listen to the keyboard and mouse at the
Windows system level, then bring a window forward. An antivirus that
judges a program by its shape, without reading its code, can't tell
that mechanism apart from spyware. The name it shows (often `Wacatac`)
is a generic label assigned automatically, not the identification of a
known virus.

What you can check yourself: the source code is public, **no keystroke
is ever recorded** and the app **connects to no server** (except
GitHub, if you accepted the update check) — you
can confirm it in Windows Resource Monitor. Every false positive is
reported to Microsoft when a release ships, but the fix takes a few
days to propagate. Until then, you can add the `.exe` as an exclusion
in your antivirus, after checking its SHA256.

**How do I uninstall it?**
On Windows, just delete the `.exe`. Your preferences are stored in
`%APPDATA%\rorganizer\` — delete that folder for a full clean-up.
**No Windows registry changes, no service installed.** On Mac, move
ROrganizer to the Trash from Applications, then delete
`~/Library/Application Support/rorganizer/` if you want to erase your
preferences.

## Disclaimer

Third-party tool, not affiliated with Ankama Games or the Dofus game.
Use at your own risk and check the Dofus terms of service before use.

Some illustrations displayed in the application are the property of
Ankama Studio. **Dofus** and related artwork are trademarks of
Ankama — all rights reserved. They are used here for illustrative,
non-commercial purposes only.

## License

Dual-licensed at your choice:

- [MIT](LICENSE-MIT)
- [Apache 2.0](LICENSE-APACHE)

Contributions are implicitly covered by this dual licensing unless
explicitly stated otherwise.
