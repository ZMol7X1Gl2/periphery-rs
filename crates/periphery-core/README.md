# periphery-core

The brand-neutral device model behind Periphery. Drivers describe each
device's settings as data (`Setting`, `Kind`, `Value`, grouped in a
`Snapshot`, with an optional `Keymap` for keyboards) and receive changes by
setting id; the GUI and CLI render whatever a device reports without
knowing the brand.

- `Driver` finds devices, `Device` reads and writes them.
- `Role` tags standard mouse settings (DPI, polling rate, buttons…) so every
  brand's mouse gets the same page.
- `backup` saves every writable value as JSON and restores only what
  differs, checking each value before writing it.

See [adding a device](https://github.com/ZMol7X1Gl2/periphery-rs/blob/master/docs/adding-a-device.md)
and the `minimal_driver` example. The API is young and may still change
between minor versions.

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
