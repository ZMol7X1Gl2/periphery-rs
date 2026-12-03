<p align="center"><img src="docs/assets/cover.svg" alt="Periphery: one app for every mouse and keyboard" width="100%"></p>

<p align="center">
  <a href="https://zmol7x1gl2.github.io/periphery-rs/"><b>▶ Open in your browser</b></a> (no install, Chrome/Edge/Opera)
  &nbsp;·&nbsp;
  <a href="https://github.com/ZMol7X1Gl2/periphery-rs/releases/latest"><b>⬇ Download</b></a> (Windows, macOS, Linux)
  &nbsp;·&nbsp;
  <a href="https://zmol7x1gl2.github.io/periphery-rs/#demo"><b>Try the demo</b></a> (no device needed)
</p>

<p align="center"><img src="docs/assets/demo.gif" alt="Periphery: setting a mouse's polling rate, DPI and buttons, then a keyboard's keymap, per-key actuation and snap tap" width="100%"></p>

# Periphery

One app to configure mice and keyboards from different brands, instead of each
vendor's web driver. The UI knows nothing about brands: every driver describes
its settings as data and the GUI/CLI render whatever a device reports.

Currently supported:

- **Scyrox** mice: DPI stages, polling rate, sensor options, buttons (incl. fire,
  combo, media keys, macros), profiles, sleep, pairing.
- **Logitech** HID++ 2.0 mice (tested: PRO X Superlight and Superlight 2):
  battery, onboard/software mode, live DPI and polling rate, onboard profile
  editing (DPI stages, polling rate, buttons, name, reset to factory).
- **Ajazz** mice on Rongyuan firmware (AJ179 PRO / APEX / MC PRO, AJ159 PRO /
  APEX), wired or through their receiver: battery, profiles, polling rate, DPI
  stages and colours, lift-off distance, angle snapping, ripple control,
  buttons, factory reset. Not yet tested on a real mouse.
- **ROCCAT** Kone Aimo and Kone Aimo Remastered: onboard profiles, polling
  rate, DPI stages, lighting (effect, speed, brightness, zone colours), buttons
  and the Easy-Shift layer (incl. keyboard shortcuts). Desktop app only: the
  browser hides the mouse's settings interface. Tested on the Kone Aimo
  Remastered; the original Kone Aimo is not tested yet.
- **QMK/VIA** keyboards of any brand: keymap, layers, lighting menus, macros.
- **Keychron** extensions on top of VIA: magnetic-switch (Hall-effect) actuation
  and rapid trigger, global and per key; snap tap; per-key RGB; sleep timers;
  debounce, polling rate, NKRO and more where the firmware supports them.

Every device can be backed up to JSON and restored; restore writes only the
values that differ.

See **[docs/hardware.md](docs/hardware.md)** for which devices and features
have been tested on real hardware. Devices nobody has tested yet are marked
**experimental** in the app, which asks before writing the first change.

Device not supported? Periphery lists it under "Not supported yet" with a
**Request support** button that opens a prefilled
[device request](https://github.com/ZMol7X1Gl2/periphery-rs/issues?q=label%3A%22device+request%22).

## Crates

| Crate | Kind | Purpose |
|---|---|---|
| [`scyrox-hid`](crates/scyrox-hid) | library | Scyrox mouse protocol (HID transport, flash map, encodings). No Periphery dependency. |
| [`qmk-via`](crates/qmk-via) | library | QMK/VIA raw-HID protocol, keycodes, layout definitions, macros, menus, and Keychron extensions. No Periphery dependency. |
| [`logitech-hidpp`](crates/logitech-hidpp) | library | Logitech HID++ 2.0: feature discovery, battery, DPI, report rate, onboard profiles (format + CRC). No Periphery dependency. |
| [`rongyuan-hid`](crates/rongyuan-hid) | library | Rongyuan firmware protocol (feature-report transport, receiver relay, PAN1080 mouse commands, Ajazz model list). No Periphery dependency. |
| [`roccat-hid`](crates/roccat-hid) | library | ROCCAT Kone Aimo protocol (feature reports, settings and button layouts, checksum). No Periphery dependency. |
| [`periphery-core`](crates/periphery-core) | library | Brand-neutral model: `Device`/`Driver` traits, setting descriptors, keymaps, per-key properties, key-pair lists, backups. |
| [`periphery-scyrox`](crates/periphery-scyrox) | adapter | Exposes `scyrox-hid` through the core model. |
| [`periphery-via`](crates/periphery-via) | adapter | Exposes `qmk-via` through the core model. |
| [`periphery-logitech`](crates/periphery-logitech) | adapter | Exposes `logitech-hidpp` through the core model. |
| [`periphery-rongyuan`](crates/periphery-rongyuan) | adapter | Exposes `rongyuan-hid` through the core model. |
| [`periphery-roccat`](crates/periphery-roccat) | adapter | Exposes `roccat-hid` through the core model. |
| [`periphery-demo`](crates/periphery-demo) | adapter | Simulated mouse and keyboard for `--demo` / `#demo`. |
| [`hid-transport`](crates/hid-transport) | library | Async HID with one API over hidapi (desktop) and WebHID (browser). |
| [`periphery`](crates/app) | app | GUI (`periphery`) and CLI (`periphery-cli`); the GUI is shared with the web app. |
| [`periphery-web`](crates/web) | app | The GUI in the browser, published to GitHub Pages. |

The protocol crates can be used on their own. Their I/O is async over
[`hid-transport`](crates/hid-transport), which uses hidapi on the desktop and
WebHID in the browser:

```rust
let api = hid_transport::Api::new().await?;
let mouse = scyrox_hid::device::Mouse::open(&api).await?;
println!("{:?}", mouse.read_settings().await?);
```

Adding a brand = a protocol crate + an adapter implementing
`periphery_core::Driver` and `Device`, registered in `crates/app/src/lib.rs`.
See **[docs/adding-a-device.md](docs/adding-a-device.md)** for the full guide
and [CONTRIBUTING.md](CONTRIBUTING.md) for contribution rules.

## Running

### In the browser

Open the GitHub Pages site in Chrome, Edge or Opera on a desktop (Firefox
and Safari have no WebHID), click **Connect a device…** and pick your
devices. Chrome remembers the choice for next time.

No supported device at hand? **Try the demo** (or open the page with
`#demo`, or run the desktop app with `--demo`) adds a simulated mouse and
keyboard. Changes stay in memory; nothing is sent to hardware.

- `master`: https://zmol7x1gl2.github.io/periphery-rs/
- any other branch: https://zmol7x1gl2.github.io/periphery-rs/<branch>/
  (lowercased, other characters than `a-z 0-9 . - _` become `-`)

Locally: `cargo install trunk`, `rustup target add wasm32-unknown-unknown`,
then `trunk serve` in `crates/web` and open http://127.0.0.1:8080/.

On Linux the browser needs the same udev rule as the desktop app
([`packaging/linux/70-periphery.rules`](packaging/linux/70-periphery.rules)).

### On the desktop

Download the archive for your system from the
[latest release](https://github.com/ZMol7X1Gl2/periphery-rs/releases/latest)
and run `periphery` (GUI) or `periphery-cli`.

- **macOS**: the binaries aren't signed, so clear the quarantine flag first:
  `xattr -d com.apple.quarantine periphery periphery-cli`.
- **Linux**: install the included udev rule once so your user can reach the
  device: `sudo cp 70-periphery.rules /etc/udev/rules.d/ && sudo udevadm
  control --reload-rules && sudo udevadm trigger`, then replug the device.

With Rust installed: `cargo install periphery-app` (installs `periphery` and
`periphery-cli`; on Linux it needs `libudev-dev`, `libgtk-3-dev` and
`libxkbcommon-dev`).

From source:

```
cargo run --release --bin periphery                 # GUI
cargo run --release --bin periphery-cli -- list     # CLI
periphery-cli show <n> | keymap <n> [layer] | set <n> <id> <value>
periphery-cli setprop <n> <id> <value|default> <row,col>...
periphery-cli backup <n> <file.json> | restore <n> <file.json> [--dry-run]
```

GUI options: `--device <name>` preselects a device, `--tab keymap[:<setting>]`
opens the keymap tab (optionally on a per-key setting such as `actuation`),
and `--tab dpi|buttons|sensor|lighting|power|specific` opens that tab of
the mouse page.

Keychron layout definitions are downloaded once from launcher.keychron.com and
cached in `periphery/definitions` under `%APPDATA%` on Windows and
`~/.config` (or `$XDG_CONFIG_HOME`) elsewhere. For other VIA keyboards, place a
definition (pre-parsed `layouts.keys` format) there as `{vid}_{pid}.json`.

## Status

Tested and untested devices and features are tracked in
[docs/hardware.md](docs/hardware.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work, as defined in the Apache-2.0 license, shall be dual
licensed as above, without any additional terms or conditions.
