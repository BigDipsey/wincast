# WinCast

A fast launcher for Windows and Linux, written in Rust with [gpui-kit](https://crates.io/crates/gpui-kit).
Press `Alt+Space`, type a few letters and press `Enter`.

![WinCast with its start page](docs/images/start.png)

## Download

Get the newest version from the [releases](https://github.com/BigDipsey/wincast/releases), unpack it and start `wincast`.
Windows may warn about an unknown publisher, because the program is not signed.

## Features

- Start apps, or switch to them when they are already open
- Search files with a preview for text, pictures and videos
- Search the web, calculate and convert units
- Clipboard history, emoji, quicklinks and snippets
- System actions like volume, brightness, night light and screenshots, system settings and window management
- Quick AI: chat with Claude, with all your chats saved and searchable
- Your own hotkey for almost every item

## Screenshots

| Apps and their actions | Files with a preview |
| --- | --- |
| ![An app with the open actions menu](docs/images/apps.png) | ![File search with the preview of a video](docs/images/files.png) |

| Calculator | Emoji |
| --- | --- |
| ![A sum with its result](docs/images/calculator.png) | ![Emoji search for heart](docs/images/emoji.png) |

| Clipboard history | Window management |
| --- | --- |
| ![Clipboard history with a copied color](docs/images/clipboard.png) | ![Commands that move a window](docs/images/windows.png) |

The screenshots show the Linux version. It looks the same on Windows, except for the fonts, the emoji and the icons of apps and files.

## Keys

| Key | What it does |
| --- | --- |
| `Alt+Space` | open or close WinCast |
| `Win` | the same on Windows, when "Open with the Windows key" is on in the settings |
| `Enter` | run the selected item |
| name + ` -a` | start an app, a file or any program like `cmd` as administrator |
| `Ctrl+K` | show all actions |
| `Ctrl+,` | open the settings |
| `Tab` | ask Quick AI |
| `volume 37`, `brightness 60` | set the exact level |
| `f`, `s`, `c`, `e` + `Space` | files, web, clipboard, emoji |

## Build

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release
```

On Linux `cargo build --release` is enough. Ubuntu needs these packages first:

```sh
sudo apt install cmake clang libfontconfig-dev libwayland-dev libx11-xcb-dev libxcb1-dev libxkbcommon-x11-dev
```

Web results need a key in `BRAVE_API_KEY`, Quick AI needs one in `ANTHROPIC_API_KEY`. Set them with `setx` on Windows or in
`~/.profile` on Linux.

## Linux

- `Ctrl+Alt+Space` opens WinCast when `Alt+Space` is already taken by the desktop.
- On Wayland, WinCast can't register global hotkeys. Add a shortcut in the settings of your desktop that runs `wincast`: a second
  start opens or closes the running one. WinCast needs XWayland there.
- On Wayland, window management and switching only reach X11 apps, and pasting needs `wtype` and a desktop that supports it.
- These programs are used when they are installed: `ffmpeg` and `pdftoppm` for previews, `playerctl` for media, `wpctl` or
  `pactl` for the volume, `ddcutil` for the brightness of external displays and `pkexec` for administrator rights.
- Night light needs GNOME or KDE. Screenshots use the tool of your desktop, or `grim` and `slurp`, `maim` or `scrot`.

## Structure

| Folder | What belongs there |
| --- | --- |
| `src/core` | the launcher and the traits that features implement |
| `src/features` | one module per feature |
| `src/ui` | everything that is drawn |
| `src/platform` | everything that talks to Windows or Linux |
| `src/storage` | everything that is saved on disk |

A new feature is a new module in `src/features` with an `add` function, plus one line in `src/features/mod.rs`.
It implements only the traits it needs:

| Trait | What it adds |
| --- | --- |
| `Page` | an own page with its own search |
| `ItemSource` | items for the main search |
| `AnswerSource` | an answer to what was typed |
| `ItemHandler` | what happens with `Enter` and in the actions menu |
| `ActionProvider` | an action for all items |
| `Screen` | an own view instead of the list |

## License

AGPL-3.0, see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
