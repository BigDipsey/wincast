# WinCast

A fast launcher for Windows, written in Rust with [gpui-kit](https://crates.io/crates/gpui-kit).
Press `Alt+Space`, type a few letters and press `Enter`.

## Features

- Start apps, or switch to them when they are already open
- Search files with a preview for text, pictures and videos
- Search the web, calculate and convert units
- Clipboard history, emoji, quicklinks and snippets
- System actions, Windows settings and window management
- Quick AI: chat with Claude
- Your own hotkey for almost every item

## Keys

| Key | What it does |
| --- | --- |
| `Alt+Space` | open or close WinCast |
| `Enter` | run the selected item |
| `Ctrl+K` | show all actions |
| `Ctrl+,` | open the settings |
| `Tab` | ask Quick AI |
| `f`, `s`, `c`, `e` + `Space` | files, web, clipboard, emoji |

## Build

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release
```

Web results need a key in `BRAVE_API_KEY`, Quick AI needs one in `ANTHROPIC_API_KEY`. Set them with `setx`.

## Structure

| Folder | What belongs there |
| --- | --- |
| `src/core` | the launcher and the traits that features implement |
| `src/features` | one module per feature |
| `src/ui` | everything that is drawn |
| `src/platform` | everything that talks to Windows |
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
