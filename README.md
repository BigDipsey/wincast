# WinCast

A fast launcher for Windows and Linux, written in Rust with [gpui-kit](https://crates.io/crates/gpui-kit).
Press `Alt+Space`, type a few letters and press `Enter`.

![WinCast with its start page](docs/images/start.png)

## Download

Get the newest version from the [releases](https://github.com/BigDipsey/wincast/releases):

| System | File | How to install |
| --- | --- | --- |
| Windows | `wincast-windows-setup.exe` | open it, no administrator rights needed |
| Ubuntu, Debian | `wincast-linux-x64.deb` | `sudo apt install ./wincast-linux-x64.deb` |
| Fedora | `wincast-linux-x64.rpm` | `sudo dnf install ./wincast-linux-x64.rpm` |
| Other Linux | `wincast-linux-x64.tar.gz` | unpack it and run `./install.sh` |

WinCast opens a short setup when you start it for the first time: pick a theme, turn on the extras you need and try the most important keys. Run
`Set Up WinCast` to go through it again, or `Learn WinCast` to practice the keys.

![The first step of the setup with six themes](docs/images/setup.png)

`wincast-windows-x64.zip` holds the program without an installer. Windows may warn about an unknown publisher, because WinCast is
not signed.

## Features

- Start apps, or switch to them when they are already open
- Search files with a preview for text, pictures and videos
- Search the web, calculate and convert units
- Clipboard history and emoji
- System actions like volume, brightness, night light and screenshots, and system settings
- One page for your device: CPU, memory, disk and network, open ports and programs, and `Enter` ends one
- Your own hotkey for almost every item
- Your own colors, corners, size and position
- Updates from GitHub, on their own if you like

These extras are off until you turn them on, in the setup or in the settings:

- Window management
- Quicklinks and snippets
- Timers that ring even when WinCast is hidden, with your own sound
- Commands in a terminal tab with the shell you like, with completions for commands, folders, git branches and npm scripts
- Your own scripts as commands, with their output
- Developer tools: UUID, password, JSON, Base64, URL, JWT, hashes and timestamps

## Screenshots

| Your device on one page | The keys in the setup |
| --- | --- |
| ![Hardware, open ports and programs](docs/images/system.png) | ![A lesson with keys that light up](docs/images/keys.png) |

| The settings | A list of colors |
| --- | --- |
| ![The settings window](docs/images/settings.png) | ![Picking an accent color](docs/images/colors.png) |

| Apps and their actions | Files with a preview |
| --- | --- |
| ![An app with the open actions menu](docs/images/apps.png) | ![File search with the preview of a video](docs/images/files.png) |

| Calculator | Emoji |
| --- | --- |
| ![A sum with its result](docs/images/calculator.png) | ![Emoji search for heart](docs/images/emoji.png) |

| Clipboard history | Window management |
| --- | --- |
| ![Clipboard history with a copied color](docs/images/clipboard.png) | ![Commands that move a window](docs/images/windows.png) |

| Timers | Encodings and hashes |
| --- | --- |
| ![A running timer and new ones](docs/images/timers.png) | ![A text in every encoding](docs/images/encodings.png) |

| Commands | Shells |
| --- | --- |
| ![Completions for a git command](docs/images/commands.png) | ![The list of shells](docs/images/shells.png) |

The screenshots show the Linux version. It looks the same on Windows, except for the fonts, the emoji and the icons of apps and files.

## Keys

| Key | What it does |
| --- | --- |
| `Alt+Space` | open or close WinCast |
| `Win` or `Super` | the same, when "Open with the Windows key" (on Linux "Super key") is on in the settings |
| `Enter` | run the selected item |
| name + ` -a` | start an app, a file or any program like `cmd` as administrator |
| `Ctrl+K` | show all actions |
| `Ctrl+Delete` | delete the selected quicklink, snippet, script, sound or clipboard entry |
| `Ctrl+,` | open the settings in their own window: `Tab` goes to the next page, the arrow keys pick and change, typing searches |
| `volume 37`, `brightness 60` | set the exact level |
| `f`, `s`, `c`, `e` + `Space` | files, web, clipboard, emoji |
| `> npm run dev` | run a command in a new terminal tab, `Tab` goes through the completions, `Shift+Tab` changes the shell, `Ctrl+Shift+Enter` runs it as administrator |
| `> cd projects` | open a terminal in this folder, the next commands start there too |
| `Edit Command Suggestions` | add your own completions for `Tab`, like `"deploy": ["staging", "production"]` |
| `port 3000` | show what uses the port, `Enter` ends it |
| `kill node` | find a running program, `Enter` ends it. `Left` and `Right` sort by CPU or memory |
| `timer 10m pizza`, `timer 15:30 call` | start a timer |
| `uuid`, `password 24`, `sha256 hello`, `base64 hello`, `timestamp 1700000000` | copy the result with `Enter` |
| `dev` + `Space` | all developer tools, used on what you copied |
| `enc` + `Space` | a table that shows your text, or what you copied, in every encoding and hash |

## Scripts

Run `Create Script` and WinCast opens a first script for you. Every script in the scripts folder (`Open Scripts Folder`) is a command that
you find by its name. Its output appears in WinCast, where `Enter` stops the script. A script keeps running when you close the
window, and it stops when you quit WinCast.

WinCast runs `.ps1`, `.bat`, `.cmd`, `.py` and `.js` on Windows, and `.sh`, `.bash`, `.py`, `.js` and `.rb` on Linux. Comments at the top
of a script set its options:

| Comment | What it does |
| --- | --- |
| `# @wincast.title Deploy Shop` | the name of the command |
| `# @wincast.description Builds and uploads it` | the text next to the name |
| `# @wincast.argument Stage` | asks for a text first and passes it to the script |
| `# @wincast.mode silent` | closes WinCast and shows the last line as a notification |
| `# @wincast.confirm yes` | asks before it runs |
| `# @wincast.folder ~/shop` | the folder it runs in |

The options of Raycast scripts, like `# @raycast.title`, work too.

## Timer sound

Run `Open Sounds Folder`, put a sound file into it and pick it in the settings under "Timers". The first 10 seconds play when a
timer rings, and opening WinCast stops it. On Linux this needs `ffplay`, `mpv`, GStreamer or PipeWire.

## Start page and hidden items

"Start page" in the settings decides what you see before you type: favorites and suggestions, only your favorites, or just a slim search
bar. `Ctrl+K` and "Hide from WinCast" removes any item from the search, and "Hidden Items" in the settings brings it back.

## Updates

WinCast asks GitHub for a new version a few times a day and shows it on the start page. Run `Update WinCast` to install it. "Updates" in
the settings can also install new versions on their own while WinCast is hidden, or turn this off. Your settings, quicklinks, snippets
and scripts stay as they are.

WinCast checks every download with the checksum from GitHub before it installs it. The Linux packages ask for your password, so they never
install on their own. `wincast-windows-x64.zip` and your own builds only open the download page. Versions before 0.3.0 can't update
themselves.

## Theme

Open the settings with `Ctrl+,` and go to "Appearance". Pick one of six themes or change colors, transparency, border, corners,
size and position one by one. Colors change right away, size and position the next time WinCast opens. "Own..." takes any color or
number you type.

WinCast changes the text, the icons or the selection a little when they would be hard to see on the colors you picked.

Everything is saved in `theme.json`, which `Edit Theme` opens. Changes in the file show up the next time you open WinCast. Leave a
line out to keep its default.

| Name | Default | What it does |
| --- | --- | --- |
| `background`, `text`, `accent` | `#19191b`, `#f2f2f2`, `#4c9dff` | colors, a light background works too |
| `opacity` | `0.95` | from `0.1` (nearly invisible) to `1` |
| `selection` | `#ffffff1a` | color of the selected row, the last two digits are its opacity |
| `border`, `border_width` | `#ffffff1f`, `1` | color and width of the border |
| `corner_radius` | `26` | `0` for square corners |
| `width`, `height` | `750`, `475` | size of the window |
| `position`, `margin` | `center`, `60` | `top`, `bottom`, `left`, `right` or two of them like `bottom right`, and the distance to the edge |
| `results` | `below` | `above` puts the search field at the bottom and the results over it |

## Build

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release
```

On Linux `cargo build --release` is enough. Ubuntu needs these packages first:

```sh
sudo apt install cmake clang libfontconfig-dev libwayland-dev libx11-xcb-dev libxcb1-dev libxkbcommon-x11-dev
```

`makensis packaging/windows/wincast.nsi` builds the Windows installer with [NSIS](https://nsis.sourceforge.io), and
`packaging/linux/build.sh` builds the Linux packages.

Search suggestions come from DuckDuckGo and need no key. Turn them off with "Web suggestions" in the settings.
Web results need a key in `BRAVE_API_KEY`. Set it with `setx` on Windows or in `~/.profile` on Linux.

## Linux

- `Ctrl+Alt+Space` opens WinCast when `Alt+Space` is already taken by the desktop.
- On Wayland, WinCast can't register global hotkeys. Add a shortcut in the settings of your desktop that runs `wincast`: a second
  start opens or closes the running one. WinCast needs XWayland there.
- The Super key on its own opens WinCast on X11 when you turn it on in the settings. On GNOME and Xfce, WinCast takes the key from the
  menu of the desktop and gives it back when you turn the setting off or quit WinCast. On other desktops, remove the key from the menu
  yourself. Wayland doesn't allow it.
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
| `packaging` | the icon and the installers for Windows and Linux |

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
