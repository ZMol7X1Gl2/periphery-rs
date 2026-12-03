# rongyuan-hid

Protocol library for mice on Rongyuan firmware, such as the Ajazz AJ179 and
AJ159 series (PAN1080 family): profiles, polling rate, DPI stages and
colours, lift-off distance, angle snapping, ripple control, buttons and
factory reset, wired or relayed through the 2.4 GHz receiver.

Not affiliated with Rongyuan or Ajazz. The wire format was recovered from
the vendor's web driver, and **it has not been tested on a real mouse
yet**. Back up before writing, and please report what works.

It doesn't depend on Periphery; its I/O is async over
[`hid-transport`](https://crates.io/crates/hid-transport), so it runs on the
desktop (hidapi) and in the browser (WebHID).

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
