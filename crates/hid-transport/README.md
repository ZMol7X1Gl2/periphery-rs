# hid-transport

Async HID access with one API over [hidapi](https://crates.io/crates/hidapi)
on the desktop and WebHID in the browser (`wasm32`).

Byte layouts follow hidapi on both, so protocol code is the same everywhere:
the first byte of a written report is the report id (0 for devices without
numbered reports), and a read input report starts with its report id only
when the device numbers its reports.

```rust
let api = hid_transport::Api::new().await?;
for info in api.devices() {
    println!("{:04x}:{:04x} page {:04x}", info.vendor_id, info.product_id, info.usage_page);
}
```

The desktop backend blocks inside its `async fn`s; drive it with a simple
executor such as `pollster::block_on` on a thread that may block. In the
browser, `Api::request` shows the WebHID device picker.

It also has an opt-in record of the reports exchanged (`traffic`), for bug
reports.

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
