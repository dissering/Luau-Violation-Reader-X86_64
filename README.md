# Luau Violation Reader (Elixir)

External read-only memory reader that reports the Luau security-bit mask inside
the **Elixir** game client (`ElixirGameClient.exe`). It opens the client with
process-read access only, finds the manually mapped `libroblox.so` guest,
locates live `ScriptContext` objects, and prints whether the three tracked Luau
violation checks are clean or cleared.

This build is for **Elixir**, not Roblox Player. It is based on the original
Luau-Violation-Reader concept by PaperNikky.

## Download

Get the compiled Windows x86-64 executable from the
[Releases](https://github.com/dissering/Luau-Violation-Reader-X86_64/releases/latest)
page:

- `luau-violation-reader.exe`

No installer, DLLs, or injection required.

## Build from source

Requirements: Rust 1.77+ on Windows x86-64 with the MSVC toolchain.

```
cargo build --release --offline
```

The binary is written to `target\release\luau-violation-reader.exe`.

## Usage

1. Start the Elixir game client and wait until you are in a game.
2. Run `luau-violation-reader.exe`.
3. It finds `ElixirGameClient.exe` automatically and prints one line per second.

```
violations: 0x7 (clean) g=0x7 a=0x7
violations: 0x6 (detected) g=0x7 a=0x6 cleared=gc-object(29)
```

### Options

```
luau-violation-reader.exe                # auto-detect ElixirGameClient.exe
luau-violation-reader.exe --pid 2696     # attach to a specific client
luau-violation-reader.exe --once         # print one sample and exit
luau-violation-reader.exe --help
```

With multiple game clients open, use `--pid <pid>` to choose one.

## What the bits mean

Bits 28..30 in `global_State + 0x630` are the tracked Luau security checks:

| Bit | Name | Clean value |
| --- | --- | --- |
| 28 | vm-operand | set |
| 29 | gc-object | set |
| 30 | bytecode-sig | set |

A set bit means clean. A cleared bit is listed under `cleared=...` in the
output, and the line is marked `(detected)` when any bit is clear.

- `g=` is the mask from the ScriptContext global state slot.
- `a=` is the mask from the actor state slot.
- `violations:` is the combined result, or the worst mask across all found
  ScriptContext objects.

## Elixir build pinned

- Roblox Android x86-64 `2.750.0.2046` (version code 25104)
- Mapped ELF image name: `libroblox.so`

The reader only requests `PROCESS_VM_READ | PROCESS_QUERY_INFORMATION`. It never
writes to or calls into the game.

## Troubleshooting

- `no ElixirGameClient.exe process is running` — start the Elixir game client
  first, or pass `--pid <pid>`.
- `OpenProcess(<pid>) failed (5)` — the reader is running with a restricted
  token, for example from a sandboxed folder. Move the exe to a normal folder
  such as `Documents` or `%TEMP%` and run it there.
- `mapped libroblox.so ELF image was not found` — the client is still starting,
  or the game build changed.
- `no ScriptContext object found` / `failed to read state` — the game is still
  loading or changing servers; the reader will rescan automatically.
- When Elixir updates its client build, the offsets need to be updated.

## Contact

- Discord: `dissering`
- GitHub: [dissering](https://github.com/dissering)
- Repository: [dissering/Luau-Violation-Reader-X86_64](https://github.com/dissering/Luau-Violation-Reader-X86_64)

## Credits and disclaimer

Based on the Luau-Violation-Reader idea by PaperNikky. Educational purposes
only; use at your own risk.
