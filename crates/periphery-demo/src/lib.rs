//! Simulated devices, to try Periphery (and record it) without hardware.
//! They keep every change in memory and forget it on the next scan. They
//! report the same kind of settings as the real drivers, so the UI treats
//! them like any other mouse or keyboard.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};
use periphery_core::Kind;
use periphery_core::{
    ButtonPos, Device, DeviceInfo, DeviceKind, Group, KeyPair, KeyPairList, KeyProperty, KeycodeGroup, Keymap, LayoutKey, Role, Setting,
    Snapshot, Value, async_trait,
};
use qmk_via::keycodes;

/// A fresh set of demo devices.
pub fn devices() -> Vec<Box<dyn Device>> {
    vec![Box::new(DemoMouse::new()), Box::new(DemoKeyboard::new())]
}

/// Current values by setting id; the snapshot is rebuilt from them.
#[derive(Default)]
struct Values(HashMap<String, Value>);

impl Values {
    fn int(&self, id: &str, default: i64) -> i64 {
        self.0.get(id).and_then(Value::as_int).unwrap_or(default)
    }

    fn bool(&self, id: &str, default: bool) -> bool {
        self.int(id, default as i64) != 0
    }

    fn color(&self, id: &str, default: [u8; 3]) -> [u8; 3] {
        match self.0.get(id) {
            Some(Value::Color(c)) => *c,
            _ => default,
        }
    }

    /// Checks `value` against the setting `id` in `snap`, then keeps it.
    fn set(&mut self, snap: &Snapshot, id: &str, value: &Value) -> Result<()> {
        let s = snap.find(id).with_context(|| format!("no setting {id}"))?;
        s.check(value)?;
        if !matches!(value, Value::Unit) {
            self.0.insert(id.into(), value.clone());
        }
        Ok(())
    }
}

const DEMO_NOTE: &str = "Simulated: nothing is sent to hardware";

pub struct DemoMouse {
    info: DeviceInfo,
    v: Values,
}

const STAGES: usize = 6;
const DEFAULT_DPI: [i64; STAGES] = [400, 800, 1600, 3200, 6400, 12800];
const DEFAULT_COLORS: [[u8; 3]; STAGES] = [[255, 64, 64], [64, 160, 255], [64, 220, 120], [255, 200, 40], [200, 80, 255], [255, 255, 255]];

/// Button actions, worded like the real drivers' so the picker sorts them.
const ACTIONS: &[&str] = &[
    "Left click",
    "Right click",
    "Middle click",
    "Back",
    "Forward",
    "Double click",
    "Scroll up",
    "Scroll down",
    "Scroll left",
    "Scroll right",
    "DPI +",
    "DPI -",
    "DPI cycle",
    "DPI shift (hold)",
    "Play / pause",
    "Next track",
    "Previous track",
    "Volume up",
    "Volume down",
    "Mute",
    "Copy (Ctrl+C)",
    "Paste (Ctrl+V)",
    "Keyboard shortcut",
    "Fire button",
    "Macro",
    "Profile cycle",
    "Polling rate switch",
    "Disabled",
];

const BUTTONS: &[(ButtonPos, &str, &str)] = &[
    (ButtonPos::Left, "Left button", "Left click"),
    (ButtonPos::Right, "Right button", "Right click"),
    (ButtonPos::Middle, "Wheel click", "Middle click"),
    (ButtonPos::Back, "Back button", "Back"),
    (ButtonPos::Forward, "Forward button", "Forward"),
    (ButtonPos::Top, "Top button", "DPI cycle"),
];

fn action(label: &str) -> i64 {
    ACTIONS.iter().position(|a| *a == label).unwrap() as i64
}

impl DemoMouse {
    fn new() -> Self {
        DemoMouse {
            info: DeviceInfo {
                brand: "Demo".into(),
                model: "Wireless Mouse (simulated)".into(),
                kind: DeviceKind::Mouse,
                vid: 0xffff,
                pid: 0xde01,
                experimental: false,
            },
            v: Values::default(),
        }
    }

    fn build(&self) -> Snapshot {
        let v = &self.v;
        let mut out = Snapshot::default();
        out.status.push(("Connection".into(), "2.4 GHz receiver".into()));
        out.status.push(("Battery".into(), "82%".into()));
        out.status.push(("Firmware".into(), "1.4.2".into()));
        out.status.push(("Demo".into(), DEMO_NOTE.into()));

        let mut g = Group::new("Profile");
        g.push_as(
            Role::Profile,
            Setting::new(
                "profile",
                "Onboard profile",
                Kind::choice((0..4).map(|i| (i, format!("Profile {}", i + 1)))),
                Value::Int(v.int("profile", 0)),
            ),
        );
        out.groups.push(g);

        let mut perf = Group::new("Performance");
        perf.push_as(
            Role::PollingRate,
            Setting::new(
                "rate",
                "Polling rate",
                Kind::choice([125, 250, 500, 1000, 2000, 4000, 8000].map(|r| (r, format!("{r} Hz")))),
                Value::Int(v.int("rate", 1000)),
            ),
        );
        let stages = v.int("stages", 4);
        perf.push_as(Role::StageCount, Setting::new("stages", "DPI stages", Kind::range(1, STAGES as i64), Value::Int(stages)));
        perf.push_as(
            Role::ActiveStage,
            Setting::new(
                "stage",
                "Active stage",
                Kind::choice((0..stages).map(|i| (i, format!("Stage {}", i + 1)))),
                Value::Int(v.int("stage", 1).min(stages - 1)),
            ),
        );
        out.groups.push(perf);

        let mut dpi = Group::new("DPI");
        for i in 0..stages as usize {
            dpi.push_as(
                Role::Dpi(i as u8),
                Setting::new(
                    format!("dpi.{i}"),
                    format!("Stage {} DPI", i + 1),
                    Kind::range_unit(50, 26000, 50, 1.0, " DPI"),
                    Value::Int(v.int(&format!("dpi.{i}"), DEFAULT_DPI[i])),
                ),
            );
            dpi.push_as(
                Role::StageColor(i as u8),
                Setting::new(
                    format!("color.{i}"),
                    format!("Stage {} colour", i + 1),
                    Kind::Color,
                    Value::Color(v.color(&format!("color.{i}"), DEFAULT_COLORS[i])),
                ),
            );
        }
        out.groups.push(dpi);

        let mut buttons = Group::new("Buttons");
        let options: Vec<(i64, String)> = ACTIONS.iter().enumerate().map(|(i, a)| (i as i64, a.to_string())).collect();
        for (k, (pos, label, default)) in BUTTONS.iter().enumerate() {
            let id = format!("button.{k}");
            buttons.push_as(
                Role::Button(*pos),
                Setting::new(&id, *label, Kind::Choice(options.clone()), Value::Int(v.int(&id, action(default)))),
            );
            if v.int(&id, action(default)) == action("Fire button") {
                let id = format!("fire.{k}");
                buttons.push_as(
                    Role::ButtonOption(*pos),
                    Setting::new(&id, "  Fire interval", Kind::range_unit(10, 255, 1, 1.0, " ms"), Value::Int(v.int(&id, 40))),
                );
            }
        }
        out.groups.push(buttons);

        let mut sensor = Group::new("Sensor");
        sensor.push_as(
            Role::LiftOff,
            Setting::new("lod", "Lift-off distance", Kind::choice([(1, "0.7 mm"), (2, "1 mm"), (3, "2 mm")]), Value::Int(v.int("lod", 2))),
        );
        sensor.push_as(Role::MotionSync, Setting::toggle("motion_sync", "Motion sync", v.bool("motion_sync", true)));
        sensor.push_as(
            Role::AngleSnap,
            Setting::toggle("angle_snap", "Angle snapping", v.bool("angle_snap", false)).help("Straightens slightly diagonal movements"),
        );
        sensor.push_as(Role::Ripple, Setting::toggle("ripple", "Ripple control", v.bool("ripple", false)));
        sensor.push_as(
            Role::Debounce,
            Setting::new("debounce", "Debounce", Kind::range_unit(0, 20, 1, 1.0, " ms"), Value::Int(v.int("debounce", 4)))
                .help("Raise it if a button double-clicks"),
        );
        out.groups.push(sensor);

        let mut light = Group::new("Lighting");
        light.push_as(
            Role::Lighting,
            Setting::new(
                "effect",
                "Effect",
                Kind::choice([(0, "Off"), (1, "Static"), (2, "Breathing"), (3, "Spectrum")]),
                Value::Int(v.int("effect", 2)),
            ),
        );
        light.push_as(
            Role::Lighting,
            Setting::new("brightness", "Brightness", Kind::range_unit(0, 100, 5, 1.0, "%"), Value::Int(v.int("brightness", 60))),
        );
        light.push_as(
            Role::Lighting,
            Setting::new("light_color", "Colour", Kind::Color, Value::Color(v.color("light_color", [120, 90, 255]))),
        );
        out.groups.push(light);

        let mut power = Group::new("Power & wireless");
        power.push_as(
            Role::Sleep,
            Setting::new(
                "sleep",
                "Sleep after",
                Kind::choice([(30, "30 s"), (60, "1 min"), (300, "5 min"), (600, "10 min")]),
                Value::Int(v.int("sleep", 60)),
            ),
        );
        power.push_as(
            Role::Wireless,
            Setting::toggle("long_range", "Long-range mode", v.bool("long_range", false))
                .help("Stronger signal at distance; shortens battery life"),
        );
        power.push_as(Role::FactoryReset, Setting::action("reset", "Factory reset", Some("Reset every setting to factory defaults?")));
        out.groups.push(power);
        out
    }
}

#[async_trait(?Send)]
impl Device for DemoMouse {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    async fn snapshot(&mut self) -> Result<Snapshot> {
        Ok(self.build())
    }

    async fn set(&mut self, id: &str, value: &Value) -> Result<()> {
        if id == "reset" {
            self.v = Values::default();
            return Ok(());
        }
        let snap = self.build();
        self.v.set(&snap, id, value)
    }
}

pub struct DemoKeyboard {
    info: DeviceInfo,
    v: Values,
    codes: Vec<Vec<u16>>,
    /// Per-key values by property id, `row * COLS + col`.
    props: HashMap<String, Vec<Option<Value>>>,
    pairs: Vec<KeyPair>,
}

const ROWS: u8 = 6;
const COLS: u8 = 16;
const LAYERS: u8 = 2;
const FN: u16 = 0x5220 + 1; // MO(1)
const TRNS: u16 = 0x01;

/// A 75% layout: (keycode, width) per row; matrix columns follow the order.
fn layout() -> Vec<Vec<(u16, f32)>> {
    let one = |codes: &[u16]| codes.iter().map(|c| (*c, 1.0)).collect::<Vec<_>>();
    let letters = |s: &str| s.bytes().map(|b| (0x04 + (b - b'a') as u16, 1.0)).collect::<Vec<_>>();
    let mut rows = Vec::new();
    // Esc F1..F12 PrtSc Del Home
    let mut r: Vec<u16> = vec![0x29];
    r.extend(0x3A..=0x45);
    r.extend([0x46, 0x4C, 0x4A]);
    rows.push(one(&r));
    // ` 1..0 - = Bksp PgUp
    let mut r = vec![(0x35, 1.0)];
    r.extend((0x1E..=0x27).map(|c| (c, 1.0)));
    r.extend([(0x2D, 1.0), (0x2E, 1.0), (0x2A, 2.0), (0x4B, 1.0)]);
    rows.push(r);
    let mut r = vec![(0x2B, 1.5)];
    r.extend(letters("qwertyuiop"));
    r.extend([(0x2F, 1.0), (0x30, 1.0), (0x31, 1.5), (0x4E, 1.0)]);
    rows.push(r);
    let mut r = vec![(0x39, 1.75)];
    r.extend(letters("asdfghjkl"));
    r.extend([(0x33, 1.0), (0x34, 1.0), (0x28, 2.25), (0x4D, 1.0)]);
    rows.push(r);
    let mut r = vec![(0xE1, 2.25)];
    r.extend(letters("zxcvbnm"));
    r.extend([(0x36, 1.0), (0x37, 1.0), (0x38, 1.0), (0xE5, 1.75), (0x52, 1.0)]);
    rows.push(r);
    rows.push(vec![
        (0xE0, 1.25),
        (0xE3, 1.25),
        (0xE2, 1.25),
        (0x2C, 6.25),
        (0xE6, 1.0),
        (FN, 1.0),
        (0xE4, 1.0),
        (0x50, 1.0),
        (0x51, 1.0),
        (0x4F, 1.0),
    ]);
    rows
}

/// Fn layer: media keys on the F row, the rest falls through.
fn fn_layer(row: usize, col: usize) -> u16 {
    const F_ROW: [u16; 12] = [0xBE, 0xBD, 0xC1, 0xC2, 0x7821, 0x7820, 0xAC, 0xAE, 0xAB, 0xA8, 0xAA, 0xA9];
    match (row, col) {
        (0, 1..=12) => F_ROW[col - 1],
        _ => TRNS,
    }
}

impl DemoKeyboard {
    fn new() -> Self {
        let n = ROWS as usize * COLS as usize;
        let mut codes = vec![vec![0u16; n]; LAYERS as usize];
        for (r, row) in layout().iter().enumerate() {
            for (c, (code, _)) in row.iter().enumerate() {
                codes[0][r * COLS as usize + c] = *code;
                codes[1][r * COLS as usize + c] = fn_layer(r, c);
            }
        }
        // WASD tuned for gaming: shallower actuation with rapid trigger.
        let wasd = [(2, 2), (3, 1), (3, 2), (3, 3)];
        let mut actuation = vec![None; n];
        let mut mode = vec![None; n];
        let mut color = vec![Some(Value::Color([90, 70, 220])); n];
        for (r, c) in wasd {
            let i = r * COLS as usize + c;
            actuation[i] = Some(Value::Int(8));
            mode[i] = Some(Value::Int(1));
            color[i] = Some(Value::Color([255, 120, 40]));
        }
        for (r, row) in layout().iter().enumerate() {
            for c in row.len()..COLS as usize {
                color[r * COLS as usize + c] = None;
            }
        }
        let props = HashMap::from([("actuation".to_string(), actuation), ("mode".to_string(), mode), ("color".to_string(), color)]);
        DemoKeyboard {
            info: DeviceInfo {
                brand: "Demo".into(),
                model: "75% Magnetic Keyboard (simulated)".into(),
                kind: DeviceKind::Keyboard,
                vid: 0xffff,
                pid: 0xde02,
                experimental: false,
            },
            v: Values::default(),
            codes,
            props,
            // A and D (counter-strafing): the last pressed wins.
            pairs: vec![KeyPair { a: (3, 1), b: (3, 3), mode: 1 }],
        }
    }

    fn keymap(&self) -> Keymap {
        let mut layout_keys = Vec::new();
        for (r, row) in layout().iter().enumerate() {
            let y = r as f32 + if r > 0 { 0.25 } else { 0.0 };
            let mut x = 0.0;
            // Every row is 16 units wide (the Shift row leaves a gap right of
            // Up), so placing keys side by side lines up the right column.
            for (c, (_, w)) in row.iter().enumerate() {
                layout_keys.push(LayoutKey { row: r as u8, col: c as u8, x, y, w: *w, h: 1.0 });
                x += w;
            }
        }
        let labels =
            self.codes.iter().map(|l| l.iter().map(|c| if *c == 0 { String::new() } else { keycodes::label(*c, &[]) }).collect()).collect();
        let mm = |min: i64| Kind::range_unit(min, 40, 1, 0.1, " mm");
        let prop = |id: &str, label: &str, help: &str, kind: Kind, default_label: &str, resettable: bool| KeyProperty {
            id: id.into(),
            label: label.into(),
            help: Some(help.into()),
            kind,
            values: self.props[id].clone(),
            default_label: default_label.into(),
            resettable,
        };
        Keymap {
            rows: ROWS,
            cols: COLS,
            layout: layout_keys,
            layer_names: vec!["0: Base".into(), "1: Fn".into()],
            codes: self.codes.clone(),
            labels,
            catalog: keycodes::catalog(LAYERS, 0, &[]).into_iter().map(|g| KeycodeGroup { label: g.label, codes: g.codes }).collect(),
            properties: vec![
                prop(
                    "actuation",
                    "Actuation point",
                    "How far each key travels before it registers. Keys showing “global” follow the setting on the Settings tab.",
                    mm(1),
                    "global",
                    true,
                ),
                prop(
                    "mode",
                    "Rapid trigger",
                    "Fixed actuation or rapid trigger, per key.",
                    Kind::choice([(0, "Fixed"), (1, "Rapid")]),
                    "global",
                    true,
                ),
                prop("color", "Key colour", "Per-key colours show when the lighting effect is “Per key”.", Kind::Color, "", false),
            ],
            pair_lists: vec![KeyPairList {
                id: "snap".into(),
                label: "Snap tap (SOCD)".into(),
                help: Some("When both keys of a pair are held, decides which one counts — e.g. A/D for counter-strafing.".into()),
                max: 20,
                modes: vec![
                    (1, "Last pressed wins".into()),
                    (2, "First key wins".into()),
                    (3, "Second key wins".into()),
                    (4, "Neutral".into()),
                ],
                pairs: self.pairs.clone(),
            }],
        }
    }

    fn build(&self) -> Snapshot {
        let v = &self.v;
        let mut out = Snapshot::default();
        out.status.push(("Connection".into(), "USB".into()));
        out.status.push(("Firmware".into(), "QMK 0.26 / VIA 12".into()));
        out.status.push(("Demo".into(), DEMO_NOTE.into()));

        let mut he = Group::new("Magnetic switches");
        he.push(
            Setting::new(
                "he.actuation",
                "Global actuation point",
                Kind::range_unit(1, 40, 1, 0.1, " mm"),
                Value::Int(v.int("he.actuation", 20)),
            )
            .help("Keys without their own value on the Keymap tab use this."),
        );
        he.push(Setting::toggle("he.rapid", "Rapid trigger", v.bool("he.rapid", false)).help("Resets a key as soon as it starts rising."));
        he.push(Setting::new(
            "he.rt_press",
            "Rapid-trigger sensitivity",
            Kind::range_unit(1, 20, 1, 0.1, " mm"),
            Value::Int(v.int("he.rt_press", 3)),
        ));
        out.groups.push(he);

        let mut light = Group::new("Lighting");
        light.push(Setting::new(
            "rgb.effect",
            "Effect",
            Kind::choice([(0, "Off"), (1, "Solid colour"), (2, "Breathing"), (3, "Rainbow wave"), (4, "Reactive"), (5, "Per key")]),
            Value::Int(v.int("rgb.effect", 5)),
        ));
        light.push(Setting::new(
            "rgb.brightness",
            "Brightness",
            Kind::range_unit(0, 100, 5, 1.0, "%"),
            Value::Int(v.int("rgb.brightness", 80)),
        ));
        light.push(Setting::new("rgb.speed", "Speed", Kind::range(0, 4), Value::Int(v.int("rgb.speed", 2))));
        light.push(Setting::new("rgb.color", "Colour", Kind::Color, Value::Color(v.color("rgb.color", [90, 70, 220]))));
        out.groups.push(light);

        let mut misc = Group::new("Keyboard");
        misc.push(Setting::new(
            "rate",
            "Polling rate",
            Kind::choice([125, 250, 500, 1000, 8000].map(|r| (r, format!("{r} Hz")))),
            Value::Int(v.int("rate", 8000)),
        ));
        misc.push(Setting::toggle("nkro", "N-key rollover", v.bool("nkro", true)));
        misc.push(Setting::new(
            "sleep",
            "Sleep after",
            Kind::choice([(0, "Never"), (300, "5 min"), (900, "15 min")]),
            Value::Int(v.int("sleep", 300)),
        ));
        out.groups.push(misc);

        out.keymap = Some(self.keymap());
        out
    }
}

#[async_trait(?Send)]
impl Device for DemoKeyboard {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    async fn snapshot(&mut self) -> Result<Snapshot> {
        Ok(self.build())
    }

    async fn set(&mut self, id: &str, value: &Value) -> Result<()> {
        let snap = self.build();
        self.v.set(&snap, id, value)
    }

    async fn set_key(&mut self, layer: u8, row: u8, col: u8, code: u16) -> Result<()> {
        if row >= ROWS || col >= COLS {
            bail!("no key at {row},{col}");
        }
        let layer = self.codes.get_mut(layer as usize).context("no such layer")?;
        layer[row as usize * COLS as usize + col as usize] = code;
        Ok(())
    }

    async fn set_key_property(&mut self, id: &str, keys: &[(u8, u8)], value: Option<&Value>) -> Result<()> {
        let km = self.keymap();
        let prop = km.properties.iter().find(|p| p.id == id).with_context(|| format!("no per-key setting {id}"))?;
        if let Some(v) = value {
            Setting::new(id, prop.label.clone(), prop.kind.clone(), v.clone()).check(v)?;
        }
        let values = self.props.get_mut(id).unwrap();
        for (r, c) in keys {
            if let Some(slot) = values.get_mut(*r as usize * COLS as usize + *c as usize) {
                *slot = value.cloned();
            }
        }
        Ok(())
    }

    async fn set_key_pairs(&mut self, id: &str, pairs: &[KeyPair]) -> Result<()> {
        if id != "snap" {
            bail!("no key pair setting {id}");
        }
        self.pairs = pairs.to_vec();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block<F: std::future::Future>(f: F) -> F::Output {
        // The demo devices never await anything, so one poll finishes them.
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(waker);
        let mut f = std::pin::pin!(f);
        match f.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(v) => v,
            std::task::Poll::Pending => panic!("demo device awaited"),
        }
    }

    #[test]
    fn mouse_keeps_changes_and_checks_them() {
        let mut m = DemoMouse::new();
        block(m.set("rate", &Value::Int(4000))).unwrap();
        block(m.set("stages", &Value::Int(2))).unwrap();
        let s = block(m.snapshot()).unwrap();
        assert_eq!(s.find("rate").unwrap().value, Value::Int(4000));
        assert!(s.find("dpi.2").is_none());
        assert!(block(m.set("rate", &Value::Int(3))).is_err());
        block(m.set("reset", &Value::Unit)).unwrap();
        assert_eq!(block(m.snapshot()).unwrap().find("rate").unwrap().value, Value::Int(1000));
    }

    #[test]
    fn keyboard_layout_fits_the_matrix() {
        let mut k = DemoKeyboard::new();
        let km = block(k.snapshot()).unwrap().keymap.unwrap();
        assert!(km.layout.iter().all(|key| key.row < ROWS && key.col < COLS));
        assert!(km.layout.iter().all(|key| key.x + key.w <= 16.0 + 1e-3));
        assert_eq!(km.labels[0][0], "Esc");
        block(k.set_key(0, 0, 0, 0x04)).unwrap();
        block(k.set_key_property("actuation", &[(1, 1)], Some(&Value::Int(5)))).unwrap();
        let km = block(k.snapshot()).unwrap().keymap.unwrap();
        assert_eq!(km.labels[0][0], "A");
        assert_eq!(km.properties[0].values[COLS as usize + 1], Some(Value::Int(5)));
    }

    #[test]
    fn restore_writes_settings_that_appear_along_the_way() {
        use periphery_core::backup::{Backup, restore};
        let mut m = DemoMouse::new();
        block(m.set("stages", &Value::Int(2))).unwrap();
        block(m.set("button.0", &Value::Int(action("Fire button")))).unwrap();
        block(m.set("fire.0", &Value::Int(100))).unwrap();
        let backup = block(Backup::capture(&mut m)).unwrap();
        block(m.set("reset", &Value::Unit)).unwrap();

        let dry = block(restore(&mut m, &backup, true)).unwrap();
        assert!(dry.applied.iter().any(|l| l.contains("fire.0") && l.contains("if the device offers it")));
        assert_eq!(block(m.snapshot()).unwrap().find("stages").unwrap().value, Value::Int(4), "dry run writes nothing");

        let r = block(restore(&mut m, &backup, false)).unwrap();
        assert!(r.errors.is_empty() && r.skipped.is_empty(), "{r:?}");
        let s = block(m.snapshot()).unwrap();
        assert_eq!(s.find("stages").unwrap().value, Value::Int(2));
        assert_eq!(s.find("fire.0").unwrap().value, Value::Int(100));
    }

    #[test]
    fn restore_skips_values_the_device_would_reject() {
        use periphery_core::backup::{Backup, restore};
        let mut m = DemoMouse::new();
        let mut backup = block(Backup::capture(&mut m)).unwrap();
        for (id, v) in &mut backup.settings {
            match id.as_str() {
                "rate" => *v = Value::Int(3),
                "brightness" => *v = Value::Int(1000),
                "lod" => *v = Value::Text("far".into()),
                _ => {}
            }
        }
        backup.settings.push(("button.99".into(), Value::Int(0)));
        let r = block(restore(&mut m, &backup, false)).unwrap();
        assert!(r.errors.is_empty(), "{r:?}");
        for id in ["rate", "brightness", "lod", "button.99"] {
            assert!(r.skipped.iter().any(|l| l.starts_with(&format!("{id}:"))), "{id} not skipped: {r:?}");
        }
        assert_eq!(block(m.snapshot()).unwrap().find("rate").unwrap().value, Value::Int(1000));
    }

    #[test]
    fn restore_ignores_keys_and_pairs_outside_the_board() {
        use periphery_core::KeyPair;
        use periphery_core::backup::{Backup, plan};
        let mut k = DemoKeyboard::new();
        let mut backup = block(Backup::capture(&mut k)).unwrap();
        let snap = block(k.snapshot()).unwrap();
        let (id, values) = &mut backup.key_properties[0];
        let id = id.clone();
        values.push(Some(Value::Int(1))); // one key past the matrix
        values[0] = Some(Value::Text("deep".into()));
        backup.pairs[0].1 = vec![KeyPair { a: (0, 0), b: (ROWS, 0), mode: 0 }];
        let p = plan(&backup, &snap);
        assert!(p.steps.is_empty(), "{:?}", p.steps);
        assert!(p.skipped.iter().any(|l| l.starts_with(&format!("{id}: key row 0 col 0"))), "{:?}", p.skipped);
        assert!(p.skipped.iter().any(|l| l.contains("doesn't fit")), "{:?}", p.skipped);

        backup.cols += 1;
        assert!(plan(&backup, &snap).skipped.iter().any(|l| l.starts_with("keymap:")));
    }
}
