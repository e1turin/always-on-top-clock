# Always on Top Clock

Keep a clock or timer above your other windows while you work. Choose from four independent desktop apps for macOS, Windows, and Linux.

**[Download the desktop apps](https://github.com/e1turin/always-on-top-clock/releases/latest)** · [Try it in your browser](https://e1turin.github.io/always-on-top-clock/) · [Build from source](#build-from-source)

![Clock showing 15:38:45, Vertical Clock with hours above minutes, Pomodoro Timer on a five-minute break, and Stopwatch with four saved intervals](assets/screenshots/widgets.webp)

## Get started

Choose **Clock**, **Vertical Clock**, **Pomodoro Timer**, or **Stopwatch** from the [latest release](https://github.com/e1turin/always-on-top-clock/releases/latest). Download the ZIP for your platform. The default theme is dark. For a light background, choose the file with `Light` in its name.

| Platform | Example download | How to run |
| --- | --- | --- |
| macOS | `Clock.zip` | Unzip and drag `Clock.app` to Applications. |
| Windows | `Clock-Windows.zip` | Extract the ZIP and open `Clock.exe`. |
| Linux (x86-64) | `Clock-Linux.zip` | Extract the ZIP and run `./Clock` from the extracted folder. |

On first launch, macOS may warn that Apple couldn't verify the app. The bundles use ad hoc signatures and aren't notarized. Windows SmartScreen may also warn because the executables are unsigned.

To try the clocks or Pomodoro timer without installing anything, open the [web version](https://e1turin.github.io/always-on-top-clock/), choose a mode, and click **Start PiP** in a browser that supports picture-in-picture. The stopwatch is desktop-only.

## Arrange your widgets

Drag a widget by its background to move it. **Clock** shows local time in 24-hour format with seconds. **Vertical Clock** stacks hours above minutes. Resize either clock to fit your workspace. The two timers have fixed sizes.

On macOS, widgets follow you across Spaces. On Linux, your window manager determines whether they stay on top.

Click a widget before using its shortcuts. You can open several independent timers at once.

| Action | macOS | Windows and Linux |
| --- | --- | --- |
| Open another window of the same app | `⌘ N` | `Ctrl+N` |
| Close the active window | `⌘ W` | `Ctrl+W` |
| Quit the app and close all its windows | `⌘ Q` | `Ctrl+Q` |

## Use the timers

| Pomodoro Timer | Stopwatch |
| --- | --- |
| ![A running work session and a paused break, with play or pause, skip, and reset controls](assets/screenshots/pomodoro.webp) | ![The stopwatch with an interval count of four and the list of four saved times](assets/screenshots/stopwatch.webp) |
| Work for **25 minutes**, then take a **5-minute break**. Every fourth break lasts **15 minutes**. The dots track your progress through the cycle. | Press **Play** to start or resume. **Reset** saves the elapsed time as an interval. If the stopwatch is running, the next interval starts immediately. |
| Press **Play** to start each phase. **Skip** moves to the next phase and waits. **Reset** returns to the first work session. | Click the **interval count** at the bottom left to review saved times. Use the back arrow to return. Closing the window clears its history. |

## Build from source

The desktop apps use Rust and [GPUI](https://gpui.rs/). Each [widget](src/bin/) has its own entry point. They share [themes, timer icons, clock updates, and window shortcuts](src/lib.rs).

Install [rustup](https://rustup.rs/) and run the commands below from the repository root. Rustup selects the [pinned toolchain](rust-toolchain.toml) automatically.

- **macOS** requires Xcode. The command below compiles shaders at runtime so you can skip the optional Metal toolchain.
- **Windows** requires Visual Studio Build Tools with **Desktop development with C++** and a Windows 10 or 11 SDK that includes `fxc.exe`.
- **Linux** requires development packages for Fontconfig, Wayland, X11/XCB, and xkbcommon. On Debian or Ubuntu, install them with the following command.

  ```sh
  sudo apt install libfontconfig-dev libwayland-dev libx11-xcb-dev \
    libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev
  ```

Run one widget with Cargo. Replace `clock` with `vertical`, `pomodoro`, or `stopwatch` to launch a different one.

```sh
# macOS
cargo run --locked --release --bin clock --features gpui_platform/runtime_shaders

# Windows or Linux
cargo run --locked --release --bin clock
```

Dark is the default. Append `--features light-theme` to either command for a light build. To compile all four apps together, use `cargo build --locked --release --bins` with the same platform and theme flags.

<details>
<summary>Package both themes</summary>

Run the Python script for your platform. Each script builds all four apps in both themes.

| Platform | Command | Output | Staged binaries |
| --- | --- | --- | --- |
| macOS | `python3 build-apps.py` | `.app` bundles in `target/apps/` | `target/binaries/` |
| Windows | `python build-windows.py` | ZIPs in `target/windows-apps/` | `target/windows-binaries/` |
| Linux | `python3 build-linux.py` | ZIPs in `target/linux-apps/` | `target/linux-binaries/` |

Pass `--skip-build` to reuse the binaries in the staging directory’s `dark/` and `light/` subdirectories. The macOS script signs bundles ad hoc and uses the [included icons](assets/icons/). To regenerate the icons, install Pillow and run `python3 misc/generate-icons.py`.

</details>

<details>
<summary>Publish a release</summary>

The [Build workflow](.github/workflows/build.yml) runs on pushes to `main`, tags matching `v*`, and manual runs. It uploads three artifacts named `apps`, `windows-apps`, and `linux-apps`.

1. Push a version tag such as `v1.0.0`.
2. Wait for the build to succeed on all three platforms.
3. In GitHub Actions, run the [Release workflow](.github/workflows/release.yml) manually with the same tag. It publishes a separate ZIP for each app, theme, and platform.

</details>

## License

[GNU General Public License v3.0 or later](LICENSE). Third-party dependencies retain their respective licenses.
