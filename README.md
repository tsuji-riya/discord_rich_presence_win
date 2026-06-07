# 🎮 Discord Rich Presence for Windows

Automatically display your active window as your Discord Rich Presence status — in real time.

![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?logo=rust)
![Platform](https://img.shields.io/badge/Platform-Windows-blue?logo=windows)
![License](https://img.shields.io/badge/License-MIT-green)

---

## ✨ Features

- 🪟 **Detects your active window** — reads the title and class name of the foreground window
- 🔄 **Live updates** — polls every 5 seconds and only pushes a Discord update when the window changes
- 💬 **Rich Presence integration** — sets your Discord activity with the window title and class name
- ⚡ **Lightweight** — runs as a background process with minimal overhead

---

## 📸 Preview

> Your Discord status will show the active window title and class name, e.g.:
>
> **Competing in** `Visual Studio Code`  
> **State:** `Chrome_WidgetWin_1`

---

## 🚀 Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (1.70 or later)
- Windows OS (Win32 API required)
- A [Discord application](https://discord.com/developers/applications) with a valid Client ID

### Installation

```bash
git clone https://github.com/tsuji-riya/discord_rich_presence_win.git
cd discord_rich_presence_win
```

### Configuration

Open `src/main.rs` and replace the Discord application Client ID in `discord.rs` with your own:

```rust
let mut client = DiscordIpcClient::new("YOUR_CLIENT_ID_HERE");
```

You can create a Discord application and get a Client ID at the [Discord Developer Portal](https://discord.com/developers/applications).

### Build & Run

```bash
cargo build --release
./target/release/discord_rich_presence_win.exe
```

> ⚠️ **Windows only.** The app will print an error and exit on non-Windows platforms.

---

## 🏗️ Project Structure

```
src/
├── main.rs        # Entry point; spawns the window-polling thread
├── discord.rs     # Discord IPC client setup and activity builder
└── windows.rs     # Win32 API calls to get the active window info
```

### How It Works

```
┌────────────────────────┐       every 5s        ┌──────────────────────┐
│   Window Polling       │ ─────────────────────► │  discord.rs          │
│   Thread (windows.rs)  │   send Activity over   │  run_activity()      │
│                        │   mpsc channel         │  client.set_activity │
└────────────────────────┘                        └──────────────────────┘
         │                                                  │
         │  GetForegroundWindow()                           │
         │  GetWindowTextW()                                ▼
         │  GetClassNameW()                        Discord IPC Socket
         ▼
   ActiveWindowInfo { title, class_name }
```

1. A background thread polls the foreground window using the Win32 API every **5 seconds**
2. If the window title has changed, it sends a new `Activity` over an `mpsc` channel
3. The main thread receives the activity and updates Discord via the IPC client

---

## 📦 Dependencies

| Crate | Purpose |
|---|---|
| [`discord-rich-presence`](https://crates.io/crates/discord-rich-presence) | Discord IPC client and activity types |
| [`winapi`](https://crates.io/crates/winapi) | Win32 API bindings (`winuser`) |
| [`anyhow`](https://crates.io/crates/anyhow) | Ergonomic error handling |

---

## ⚙️ Configuration Reference

| Constant | Default | Description |
|---|---|---|
| `UPDATE_INTERVAL` | `5s` | How often the active window is polled |
| `ActivityType` | `Competing` | The Discord activity verb shown in status |

---

## 🤝 Contributing

Contributions are welcome! Feel free to open an issue or submit a pull request.

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Commit your changes (`git commit -m 'Add my feature'`)
4. Push to the branch (`git push origin feature/my-feature`)
5. Open a Pull Request

---

## 📄 License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

---

<p align="center">Made with ❤️ and Rust</p>