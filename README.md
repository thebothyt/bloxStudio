# BloxStudio

BloxStudio is a free, open-source editor for Roblox places that runs on Android
phones and tablets. You can open a place, build in it, write scripts, test it
and save it. It also builds on desktop computers.

BloxStudio is not made or endorsed by Roblox.

## Download

Get the newest version from the
[releases page](https://github.com/TheBothYT/BloxStudio/releases/latest).

| Your device | File | How to install |
|---|---|---|
| Android 9 or newer, 64-bit | `BloxStudio-android-arm64.apk` | Open it and allow installs from unknown sources if asked |
| iPhone or iPad, iOS 15 or newer | `BloxStudio-ios-unsigned.ipa` | Sign and install it with a sideloading tool such as AltStore or Sideloadly |
| Windows, 64-bit | `BloxStudio-windows-x64-setup.exe` | Run the installer. It is unsigned, so choose **More info > Run anyway** if Windows warns you |
| Windows without installing | `BloxStudio-windows-x64.zip` | Unzip, then run `BloxStudio.exe` |
| Linux, 64-bit | `BloxStudio-linux-x64.tar.gz` | Extract, then run `bloxstudio` |
| Mac with Apple silicon | `BloxStudio-macos-arm64.tar.gz` | Extract, then run `bloxstudio`. macOS may ask you to allow it in Privacy & Security |

The Android app is the one that has been tried on a real device. The others are
newer and may have problems.

The app checks the releases page for a newer version and links you to it. **Send
Report** uploads a diagnostic log only when you press it, to the website the build was
made for; builds without one offer Copy Report and Save to File.

Android only updates an app in place when both builds are signed with the same
key. If you build your own, set the `ANDROID_KEYSTORE_*` secrets; without them,
use **File >
Download a Copy** to save your places, uninstall, then install the new build.
Uninstalling erases the app's data.

On first launch the app downloads about 60 MB of Studio's built-in content from
Roblox's servers, so use Wi-Fi if your data is limited.

## Your first few minutes

1. Start a new place.
2. Tap **Part** to add a block.
3. Pick **Move** and drag the arrows.
4. Press **Play** to walk around in your place, then **Stop** to return.
5. Use **File > Download a Copy** to keep a `.rbxl` copy outside the app.

Changes made while testing are not part of your saved edit.

## Finding your way around

| Area | What it is for |
|---|---|
| Ribbon | Tools such as Select, Move, Scale, Rotate and Part |
| 3D view | Your place |
| Explorer | Every object in the place, arranged as a tree |
| Properties | Settings for the selected object |
| Output | Messages and script errors |
| Command Bar | Run one line of Luau |

Touch and hardware tips:

- Pinch with two fingers on a selected part to scale it.
- Hold a row in the Explorer to drag it to a new parent.
- A USB or Bluetooth mouse and keyboard work, including Ctrl+Z, Ctrl+C and Ctrl+V.

## Features

- Open and save `.rbxl`, `.rbxlx`, `.rbxm` and `.rbxmx` files
- Write Luau scripts with highlighting and autocomplete
- Test with physics, characters and GUIs
- Open places from your Roblox account (**Open from Roblox**)
- Edit with others through Team Create
- Connect AI tools through MCP, which is off until you turn it on and stays on
  your device

## Signing in and account safety

You can build and save local files without signing in. Signing in is needed for
cloud places, Team Create and downloading avatar outfits. Without it, inserted
rigs are plain.

This is an unofficial app, and Roblox may not allow it under its terms. It has
not had an independent security audit. Your login is stored on your device,
unencrypted, in the app's private storage. We recommend using a spare account.

If you think an account is at risk, open Roblox in a browser, log out of all
other sessions and change your password.

## Common problems

**A rig has no clothes or textures.** Sign in, then insert it again.

**Playtest is slow.** Testing runs physics and scripts on top of drawing, so it
needs more power than editing. Try a smaller place, close other apps and let the
phone cool down. Some scripts also run slower on Android than on a computer.

**Something does not behave like Roblox Studio.** Some engine features are
still [missing](docs/ENGINE-GAPS.md). Keep a backup of any place you care about.

**Reporting a bug.** Open an issue on GitHub with your phone model, what you did,
what you expected and what happened. A screenshot or screen recording helps.

## Build it on a computer

1. Install [Rust](https://rustup.rs) 1.95 or newer.
2. On Ubuntu or Debian, also run
   `sudo apt install pkg-config libasound2-dev libudev-dev`.
3. In the project folder, run `cargo build --release`.
4. Run `./target/release/bloxstudio --demo` to open the sample scene.

You need a graphics card that supports Vulkan or OpenGL (Metal on a Mac).

## License

GPL-3.0. See [LICENSE](LICENSE), [NOTICE.md](NOTICE.md) and
[CREDITS.md](CREDITS.md). If you share a changed version, keep it under GPL-3.0,
keep those files and say what you changed.

"Roblox" and "Roblox Studio" are trademarks of Roblox Corporation.
