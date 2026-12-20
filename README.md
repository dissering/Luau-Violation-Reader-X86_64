# Luau Violation Reader (Elixir)

Read-only external reader that reports the Luau security-bit mask inside the **Elixir** game client (`ElixirGameClient.exe`). This build is for **Elixir**, not Roblox Player. Based on the original Luau-Violation-Reader idea by PaperNikky.

> [!CAUTION]
> Educational purposes only; use at your own risk. This build targets the Elixir game client (`ElixirGameClient.exe`), not Roblox Player.

> [!IMPORTANT]
> Need help or found a bug? Reach out on Discord: `dissering`, on GitHub: [dissering](https://github.com/dissering), or via the repository: [dissering/Luau-Violation-Reader-X86_64](https://github.com/dissering/Luau-Violation-Reader-X86_64).

## Alert legend

| Alert | Color | Best used for |
| --- | --- | --- |
| `[!NOTE]` | Blue | General context or background info |
| `[!TIP]` | Green | Helpful advice, shortcuts, or best practices |
| `[!IMPORTANT]` | Purple | Crucial information required to succeed |
| `[!WARNING]` | Yellow | Urgent info to avoid potential issues |
| `[!CAUTION]` | Red | Dangerous actions or data-loss risks |

```markdown
> [!NOTE]
> General context or background info

> [!TIP]
> Helpful advice, shortcuts, or best practices

> [!IMPORTANT]
> Crucial information required to succeed

> [!WARNING]
> Urgent info to avoid potential issues

> [!CAUTION]
> Dangerous actions or data-loss risks
```

## At a glance

| Item | Detail |
| --- | --- |
| Target | Elixir game client (`ElixirGameClient.exe`), not Roblox Player |
| Download | [Latest release](https://github.com/dissering/Luau-Violation-Reader-X86_64/releases/latest): `luau-violation-reader.exe` |
| Setup | No installer, DLLs, launcher, or injection required |
| Access | Read-only: requests only `PROCESS_VM_READ \| PROCESS_QUERY_INFORMATION`; never writes to or calls into the game |
| Pinned guest | Roblox Android x86-64 `2.750.0.2046` (version code 25104), mapped `libroblox.so` |

## How to use

1. Download `luau-violation-reader.exe` from the [Releases](https://github.com/dissering/Luau-Violation-Reader-X86_64/releases/latest) page.
2. Start the Elixir game client and wait until you are in a game.
3. Double-click `luau-violation-reader.exe`.

> [!TIP]
> The exe opens its own terminal window. When started from a restricted folder such as Downloads, it copies itself to `%LOCALAPPDATA%\LuauViolationReader` and relaunches there automatically so it can read the game process.

> [!WARNING]
> Keep the terminal window open while reading; press `Ctrl+C` to stop. If the reader exits with an error, the window stays open until you press `Enter` so the message can be read.

The reader finds `ElixirGameClient.exe` automatically and prints once per second:

```text
violations: 0x7 (clean) g=0x7 a=0x7
violations: 0x6 (detected) g=0x7 a=0x6 cleared=gc-object(29)
```

| Output | Meaning |
| --- | --- |
| `0x7 (clean)` | All three tracked checks are intact |
| `0x6 (detected)` and similar | At least one tracked bit is cleared |
| `cleared=` | Lists each cleared bit by name: `vm-operand`, `gc-object`, `bytecode-sig` |

> [!NOTE]
> This is a read-only scanner. It only requests `PROCESS_VM_READ | PROCESS_QUERY_INFORMATION` and never writes to or calls into the game.

## Build from source

Requirements: Rust 1.77+ on Windows x86-64 with the MSVC toolchain.

1. Open PowerShell in the repository root and build offline.

   ```powershell
   cargo build --release --offline
   ```

2. Confirm the output binary exists at `target\release\luau-violation-reader.exe`.

   ```powershell
   Test-Path .\target\release\luau-violation-reader.exe
   ```

Expected result: `target\release\luau-violation-reader.exe` is written, and `Test-Path` returns `True`.

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| `OpenProcess(...) failed (5)` | The reader was started directly in a restricted folder and could not relaunch into `%LOCALAPPDATA%`. Close any running copy and try again, or move the exe to Documents or `%TEMP%`. |
| No output or stale results after an Elixir update | When Elixir updates its client build, offsets need updating. |

## What is verified / not verified

- The reader is pinned to Elixir's current guest: Roblox Android x86-64 `2.750.0.2046` (version code 25104), mapped `libroblox.so`.
- Only `PROCESS_VM_READ | PROCESS_QUERY_INFORMATION` is requested; the reader never writes to or calls into the game.
- No local build or in-client test transcript is recorded in this README. When Elixir updates its client build, offsets need updating.

## Credits

- Original Luau-Violation-Reader by PaperNikky: [PaperNikky/Luau-Violation-Reader](https://github.com/PaperNikky/Luau-Violation-Reader)
- Elixir conversion by dissering.

## Contact

- Discord: `dissering`
- GitHub: [dissering](https://github.com/dissering)
- Repository: [dissering/Luau-Violation-Reader-X86_64](https://github.com/dissering/Luau-Violation-Reader-X86_64)

Educational purposes only; use at your own risk.
