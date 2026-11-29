# SigmaOS-wallpaper

Wallpaper setter for SigmaOS inspired by Omarchy Linux

- **Category:** Desktop/UI
- **Engine:** wallpaper
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

```sh
usage: sigmaos-wallpaper <command> [args]
commands:
  add <id> <name> <path>
  list
  get <id>
  output <name>               register an output
  set [output] <id>           set wallpaper (no output = random)
  current <output>
  cycle <output>
  random <output>
  hint <output>               theme hint for current wallpaper
```

Run `sigmaos-wallpaper --help` (or with no arguments) for usage.
