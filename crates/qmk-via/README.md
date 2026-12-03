# qmk-via

The QMK/VIA raw-HID keyboard protocol (usage page `0xFF60`): keymaps and
layers, QMK keycode labels, layout definitions, VIA custom menus (lighting)
and the dynamic macro buffer. Plus Keychron's firmware extensions:
magnetic-switch (Hall-effect) actuation and rapid trigger, snap tap,
per-key RGB, sleep timers, debounce, polling rate and NKRO.

Keychron layout definitions are downloaded from launcher.keychron.com and
cached.

It doesn't depend on Periphery; its I/O is async over
[`hid-transport`](https://crates.io/crates/hid-transport), so it runs on the
desktop (hidapi) and in the browser (WebHID).

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
