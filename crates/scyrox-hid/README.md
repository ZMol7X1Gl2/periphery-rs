# scyrox-hid

Protocol library for Scyrox mice: HID transport, the settings flash map,
DPI and button encodings, combo keys, macros, pairing and profiles.

```rust
let api = hid_transport::Api::new().await?;
let mouse = scyrox_hid::device::Mouse::open(&api).await?;
println!("{:?}", mouse.snapshot().await?);
```

Not affiliated with Scyrox. The wire format was recovered from the vendor's
web driver and tested with the 8K receiver.

It doesn't depend on Periphery; its I/O is async over
[`hid-transport`](https://crates.io/crates/hid-transport), so it runs on the
desktop (hidapi) and in the browser (WebHID).

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
