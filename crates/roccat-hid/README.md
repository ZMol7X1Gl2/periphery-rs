# roccat-hid

Protocol library for ROCCAT Kone Aimo and Kone Aimo Remastered mice:
onboard profiles, polling rate, DPI stages, lighting, button assignments and
the Easy-Shift layer, over the mouse's feature reports.

Not affiliated with ROCCAT or Turtle Beach. The wire format comes from
open-source projects (roccat-kone-aimo-linux, libratbag, OpenRGB; see the
crate docs). Tested on a Kone Aimo Remastered; the original Kone Aimo is not
tested yet.

It doesn't depend on Periphery; its I/O is async over
[`hid-transport`](https://crates.io/crates/hid-transport), so it runs on the
desktop (hidapi) and in the browser (WebHID).

Part of [Periphery](https://github.com/ZMol7X1Gl2/periphery-rs), one app to
configure mice and keyboards from different brands. Licensed under MIT or
Apache-2.0, at your option.
