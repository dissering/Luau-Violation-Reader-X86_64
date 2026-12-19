# Luau Violation Reader (Elixir)

Read-only external reader that reports the Luau security-bit mask inside the
**Elixir** game client (`ElixirGameClient.exe`). This build is for **Elixir**,
not Roblox Player. Based on the original Luau-Violation-Reader idea by
PaperNikky.

## Download

Get the latest Windows x86-64 files from the
[Releases](https://github.com/dissering/Luau-Violation-Reader-X86_64/releases/latest)
page:

- `luau-violation-reader.exe`
- `run-luau-violation-reader.cmd`

Put both files in the same folder. No installer, DLLs, or injection required.

## Usage

1. Start the Elixir game client and wait until you are in a game.
2. Double-click `run-luau-violation-reader.cmd`.

The launcher copies the reader to `%LOCALAPPDATA%\LuauViolationReader` and runs
it there, so it works even when the downloaded files are in a sandboxed folder
such as Downloads. Keep the terminal window open; press Ctrl+C to stop. If the
reader exits with an error, the window stays open so the message can be read.

Running `luau-violation-reader.exe` directly also works from a normal folder
such as Documents or `%TEMP%`.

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
- `OpenProcess(...) failed (5)` means the reader was started directly from a
  sandboxed or restricted folder. Use `run-luau-violation-reader.cmd` or move
  the exe to a normal folder such as Documents or `%TEMP%`.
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
