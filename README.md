# Luau Violation Reader (Elixir)

Read-only external reader that reports the Luau security-bit mask inside the
**Elixir** game client (`ElixirGameClient.exe`). This build is for **Elixir**,
not Roblox Player. Based on the original Luau-Violation-Reader idea by
PaperNikky.

## Download

Get the latest Windows x86-64 executable from the
[Releases](https://github.com/dissering/Luau-Violation-Reader-X86_64/releases/latest)
page:

- `luau-violation-reader.exe`

No installer, DLLs, launcher, or injection required.

## Usage

1. Start the Elixir game client and wait until you are in a game.
2. Double-click `luau-violation-reader.exe`.

The exe opens its own terminal window. When started from a restricted folder
such as Downloads, it copies itself to `%LOCALAPPDATA%\LuauViolationReader` and
relaunches there automatically so it can read the game process. Keep the
terminal window open; press Ctrl+C to stop. If the reader exits with an error,
the window stays open until you press Enter so the message can be read.

It finds `ElixirGameClient.exe` automatically and prints once per second:

```
violations: 0x7 (clean) g=0x7 a=0x7
violations: 0x6 (detected) g=0x7 a=0x6 cleared=gc-object(29)
```

`0x7 (clean)` means all three tracked checks are intact. Any cleared bit is
listed under `cleared=` (`vm-operand`, `gc-object`, `bytecode-sig`).

## Build from source

Requirements: Rust 1.77+ on Windows x86-64 with the MSVC toolchain.

```
cargo build --release --offline
```

The binary is written to `target\release\luau-violation-reader.exe`.

## Notes

- Pinned to Elixir's current guest: Roblox Android x86-64 `2.750.0.2046`
  (version code 25104), mapped `libroblox.so`.
- Only requests `PROCESS_VM_READ | PROCESS_QUERY_INFORMATION`; never writes to
  or calls into the game.
- `OpenProcess(...) failed (5)` means the reader was started directly in a
  restricted folder and could not relaunch into `%LOCALAPPDATA%`; close any
  running copy and try again, or move the exe to Documents or `%TEMP%`.
- When Elixir updates its client build, offsets need updating.

## Credits

- Original Luau-Violation-Reader by PaperNikky:
  [PaperNikky/Luau-Violation-Reader](https://github.com/PaperNikky/Luau-Violation-Reader)
- Elixir conversion by dissering.

## Contact

- Discord: `dissering`
- GitHub: [dissering](https://github.com/dissering)
- Repository: [dissering/Luau-Violation-Reader-X86_64](https://github.com/dissering/Luau-Violation-Reader-X86_64)

Educational purposes only; use at your own risk.
