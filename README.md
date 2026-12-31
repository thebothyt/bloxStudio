# BloxStudio

BloxStudio is a free, open-source editor for Roblox places. You can open a place,
change it, test it and save it. It is written in Rust and runs without Wine.

BloxStudio is not made or endorsed by Roblox.

## What you can do with it

- Move, scale and rotate parts in a 3D view
- Browse your game in the Explorer and edit it in Properties
- Write Luau scripts with highlighting and autocomplete
- Press Play to test with physics, characters and GUIs
- Open and save `.rbxl`, `.rbxlx`, `.rbxm` and `.rbxmx` files

The project is still young. Some Roblox engine features are
[missing](docs/ENGINE-GAPS.md), so keep a backup of any place you care about.

## Getting started

### Android

Open the **Actions** tab on GitHub, pick the latest **Android APK** run and
download the file under **Artifacts**. Unzip it and install the APK. You may
need to allow installs from unknown sources.

### Computer

Build it yourself:

1. Install [Rust](https://rustup.rs) 1.95 or newer.
2. On Ubuntu or Debian, also run
   `sudo apt install pkg-config libasound2-dev libudev-dev`.
3. In the project folder, run `cargo build --release`.
   The first build can take a long time.
4. Start the sample scene with `./target/release/bloxstudio --demo`.

You need a graphics card that supports Vulkan or OpenGL (Metal on a Mac).
On first launch it downloads about 60 MB of Studio's built-in content from
Roblox's servers.

## Finding your way around

| Area | Where it is | What it is for |
|---|---|---|
| Ribbon | Top | Tools such as Select, Move, Scale and Part |
| 3D view | Middle | Your place |
| Explorer | Right | Every object in the place |
| Properties | Under Explorer | Settings for the selected object |
| Output | Under the 3D view | Messages and script errors |
| Command Bar | Bottom | Run a line of Luau |

Try this first: click **Part** to add a block, pick **Move**, drag the arrows,
then press Play.

## License

GPL-3.0. See [LICENSE](LICENSE), [NOTICE.md](NOTICE.md) and
[CREDITS.md](CREDITS.md). If you share a changed version, keep it under GPL-3.0,
keep those files and say what you changed.

"Roblox" and "Roblox Studio" are trademarks of Roblox Corporation.
