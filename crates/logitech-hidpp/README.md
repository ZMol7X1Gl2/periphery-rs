# logitech-hidpp

Logitech HID++ 2.0 over the long-report vendor collection: feature
discovery, battery, DPI, report rate, lighting and onboard profiles
(including the profile format and its CRC), for mice connected by cable or
through a Lightspeed/Unifying receiver.

```rust
let api = hid_transport::Api::new().await?;
for dev in logitech_hidpp::discover(&api).await {
    let mut dev = dev?;
    println!("{} battery {:?}", dev.name().await?, dev.battery().await?);
}
```

It doesn't depend on Periphery; its I/O is async over
[`hid-transport`](https://crates.io/crates/hid-transport), so it runs on the
desktop (hidapi) and in the browser (WebHID).

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
