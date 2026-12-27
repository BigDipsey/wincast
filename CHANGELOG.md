# Changelog

## 0.6.0

### New

- The settings have their own window. Open it with `Ctrl+,`: `Tab` goes to the next page, the arrow keys pick and change, typing searches
- Every feature has its own page with its switch, its options and its hotkeys
- "Own..." takes any color or number you type

### Fixed

- WinCast has its icon in the taskbar and in the Explorer

### How to update

Run `Update WinCast` if you have 0.3.0 or newer, or install this version over the old one. Your settings stay as they are.

## 0.5.0

WinCast shows less at once, and what you need is easier to find.

### New

- One page for your device: run `System` to see CPU, memory, disk, network, open ports and programs. `Enter` ends one, `Left` and `Right` sort by CPU or memory
- Learn the most important keys in the setup: press them and they light up. Run `Learn WinCast` to try them again

### Changed

- `System` replaces `System Usage`, `Show Processes` and `Show Open Ports`. `port 3000` and `kill node` still work
- Window management, quicklinks, snippets, timers, scripts, terminal commands and developer tools are extras now. New users choose them in the setup
- The start page shows your favorites and three commands instead of fourteen, no matter how many extras are on
- The setup has four short steps

### How to update

Run `Update WinCast` if you have 0.3.0 or newer, or install this version over the old one. Your settings stay as they are, and your extras stay on. Turn off what you don't need in the settings under Extras.

## 0.4.0

### New

- Run commands in a terminal: `> npm run dev` opens a new tab in WinCast's own terminal window
- Choose the shell with `Shift+Tab`: PowerShell, Command Prompt, Git Bash and WSL on Windows, Bash, Zsh and Fish on Linux
- Complete commands with `Tab`: git, cargo, npm, docker, winget, your git branches, npm scripts and folders
- Your own completions: run `Edit Command Suggestions`
- `> cd projects` remembers the folder for the next commands
- `Ctrl+Shift+Enter` runs a command as administrator

### How to update

Run `Update WinCast` if you have 0.3.0, or install this version over the old one. Your settings stay as they are.

## 0.3.0

### New

- WinCast updates itself: it shows new versions on the start page and installs them when you want, or on its own. Your settings stay
  as they are
- Show what uses a port or your memory, and end it: `port 3000`, `kill node`
- Timers: `timer 10m pizza`, with your own sound if you like
- Your own scripts as commands, with their output
- Developer tools for UUIDs, passwords, JSON, JWT and timestamps
- A table that shows a text in every encoding and hash, and direct answers like `sha256 hello`
- System usage: CPU, memory, network, disks and the busiest programs
- Choose what the start page shows: suggestions, your favorites or just a slim search bar
- Hide any item from the search, and delete quicklinks, snippets, scripts and sounds with `Ctrl+Delete`
- Linux: open WinCast with the Super key alone (X11, off by default)
- The start page shows the shortcut of the settings

### Fixed

- WinCast needs much less memory when you have many files
- Linux: the black frame around the window is gone
- The selected item is always visible when you jump from the first to the last one with the up key

### How to update

Install this version over the old one. Later versions can then install themselves.

## 0.2.0

### New

- Installers for Windows, Ubuntu, Debian and Fedora
- A setup on the first start: pick a theme, change the look and choose what WinCast can do
- Six themes, and your own colors, transparency, border, corners, size and position
- Open WinCast with the Windows key alone (Windows, off by default)
- Set the exact volume and brightness: `volume 37`, `brightness 60`
- Night light and screenshots
- Search suggestions while you type a web search
- An app menu at the button in the lower left corner

### Fixed

- Linux: the window could hang or close right after the start
- Linux: a running WinCast that hangs is replaced when you start it again
- Icons are easy to see in light themes
- The corners of the window are clean
- Windows: the volume no longer drops to zero before it is set

### Removed

- Quick AI. WinCast no longer reads the `chats.json` in its settings folder, so you can delete it.
