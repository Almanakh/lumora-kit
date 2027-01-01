// Generated from the table of states of the repository (`states.json`): edit the table, not this
// file.

use super::Name::*;
use super::{Name, Shade, Style, Table, Tint};

const fn t(name: Name, share: f32) -> Tint {
    Tint::new(name, share)
}

const fn s(token: &'static str, tint: Option<Tint>) -> Shade {
    Shade::new(token, tint)
}

/// The table of the build.
pub static TABLE: Table = [
    // button
    [
        /* rest */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Tone, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 0.45), icon: None, shadow: [None, None] },
    ],
    // button-in-tray
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 0.45), icon: None, shadow: [None, None] },
    ],
    // button-main
    [
        /* rest */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Main, 0.45)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Main, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MainInk, 1.0), icon: None, shadow: [None, None] },
    ],
    // button-signal
    [
        /* rest */ Style { fill: Some(t(SignalPlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(SignalHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(SignalHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(SignalPlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(SignalPlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(SignalPlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(SignalPlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(SignalPlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Signal, 1.0), icon: None, shadow: [None, None] },
    ],
    // button-hushed
    [
        /* rest */ Style { fill: Some(t(Signal, 0.14)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(SignalHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(SignalHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Signal, 0.07)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Signal, 0.14)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Signal, 0.14)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Signal, 0.14)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Signal, 0.14)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
    ],
    // button-letter
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(TonePlate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneSign, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(TonePlateHover, 1.0)), light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneSign, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(TonePlateHover, 1.0)), light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneSign, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(TonePlate, 0.45)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneSign, 0.45), icon: None, shadow: [None, None] },
    ],
    // segment
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(T1, 0.12)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", Some(t(TrayShade, 1.0)))), Some(s("inset-2xs", Some(t(Lip, 1.0))))] },
        /* on-hover */ Style { fill: Some(t(T1, 0.12)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", Some(t(TrayShade, 1.0)))), Some(s("inset-2xs", Some(t(Lip, 1.0))))] },
        /* on-press */ Style { fill: Some(t(T1, 0.12)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", Some(t(TrayShade, 1.0)))), Some(s("inset-2xs", Some(t(Lip, 1.0))))] },
        /* on-disabled */ Style { fill: Some(t(T1, 0.12)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [Some(s("xs", Some(t(TrayShade, 1.0)))), Some(s("inset-2xs", Some(t(Lip, 1.0))))] },
    ],
    // select
    [
        /* rest */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T2, 1.0)), shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* press */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: Some(t(T3, 0.45)), shadow: [None, None] },
        /* on */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: Some(t(T2, 1.0)), shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(ToneQuiet, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(ToneQuiet, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Plate, 1.0)), light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 0.45), icon: Some(t(T2, 1.0)), shadow: [None, None] },
    ],
    // select-in-tray
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T2, 1.0)), shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: Some(t(T3, 0.45)), shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: Some(t(T2, 1.0)), shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 0.45), icon: Some(t(T2, 1.0)), shadow: [None, None] },
    ],
    // select-empty
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
    ],
    // chip
    [
        /* rest */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(T1, 0.22)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(T1, 0.22)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(T1, 0.22)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(T1, 0.22)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
    ],
    // tab-plate
    [
        /* rest */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 0.45), icon: None, shadow: [None, None] },
    ],
    // tab-text
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 0.45), icon: None, shadow: [None, None] },
    ],
    // tab-plate-quiet
    [
        /* rest */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Tab, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
    ],
    // tab-text-quiet
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
    ],
    // key
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Icon, 1.0)), shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T1, 1.0)), shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(T3, 0.45)), shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 1.0)), shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 1.0)), shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 1.0)), shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 0.45)), shadow: [None, None] },
    ],
    // key-tone
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Signal, 1.0)), shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Signal, 1.0)), shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Signal, 1.0)), shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Signal, 0.45)), shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 1.0)), shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 1.0)), shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 1.0)), shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: Some(t(Tone, 0.45)), shadow: [None, None] },
    ],
    // tray
    [
        /* rest */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
    // panel
    [
        /* rest */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", None)), None] },
        /* hover */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", None)), None] },
        /* press */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", None)), None] },
        /* disabled */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xs", None)), None] },
        /* on */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xl", None)), None] },
        /* on-hover */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xl", None)), None] },
        /* on-press */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xl", None)), None] },
        /* on-disabled */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("xl", None)), None] },
    ],
    // panel-flat
    [
        /* rest */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* hover */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* press */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* disabled */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: Some(t(GlassTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* on */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* on-hover */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* on-press */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
        /* on-disabled */ Style { fill: Some(t(Panel, 1.0)), light: Some(super::Beam::new(150.0, t(White, 0.05), t(Shade, 0.07))), layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("sm", Some(t(Shade, 0.5)))), None] },
    ],
    // island
    [
        /* rest */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(IslandShade, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* hover */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(IslandShade, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* press */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(IslandShade, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* disabled */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(IslandShade, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* on */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(FocusEdge, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* on-hover */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(FocusEdge, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* on-press */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(FocusEdge, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
        /* on-disabled */ Style { fill: Some(t(Raise, 1.0)), light: None, layers: [None, None], border: Some(t(FocusEdge, 1.0)), border_width: 1.0, top: Some(t(IslandTop, 1.0)), mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("md", None)), None] },
    ],
    // card
    [
        /* rest */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Card, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
    ],
    // field
    [
        /* rest */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [None, None], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextFaint, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Tray, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 0.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
    ],
    // field-empty
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextFaint, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(TextDim, 1.0), icon: None, shadow: [None, None] },
    ],
    // scroll-thumb
    [
        /* rest */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(ThumbHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(ThumbHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
    // scroll-thumb-on-canvas
    [
        /* rest */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(ThumbHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 8.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(ThumbHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 8.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Thumb, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
    // scroll-rail
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
    // list-row
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: Some(t(TextDim, 1.0)), shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: Some(t(TextDim, 1.0)), shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: Some(t(TextDim, 1.0)), shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MenuOff, 1.0), icon: Some(t(MenuOffKeys, 1.0)), shadow: [None, None] },
        /* on */ Style { fill: Some(t(Selection, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: Some(t(TextDim, 1.0)), shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Selection, 1.0)), light: None, layers: [Some(t(SelectionHover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: Some(t(TextDim, 1.0)), shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Selection, 1.0)), light: None, layers: [Some(t(SelectionHover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: Some(t(TextDim, 1.0)), shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Selection, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MenuOff, 1.0), icon: Some(t(MenuOffKeys, 1.0)), shadow: [None, None] },
    ],
    // menu
    [
        /* rest */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* hover */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* press */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* disabled */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* on */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* on-hover */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* on-press */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
        /* on-disabled */ Style { fill: Some(t(Panel, 1.0)), light: None, layers: [None, None], border: Some(t(GlassEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [Some(s("lg", None)), None] },
    ],
    // menu-row
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: Some(t(Accent, 1.0)), opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: Some(t(Accent, 1.0)), opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MenuOff, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: Some(t(Accent, 1.0)), opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: Some(t(Accent, 1.0)), opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(MenuOff, 1.0), icon: None, shadow: [None, None] },
    ],
    // volume-bar
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
    // choice-card
    [
        /* rest */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(ChoiceEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(ChoiceEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(ChosenLine, 1.0)), border_width: 2.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(ChosenLine, 1.0)), border_width: 2.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(ChosenLine, 1.0)), border_width: 2.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(ChosenLine, 1.0)), border_width: 2.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
    ],
    // choice-way
    [
        /* rest */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Control, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(ControlHover, 1.0)), light: None, layers: [None, None], border: Some(t(Edge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Text, 1.0), icon: None, shadow: [None, None] },
    ],
    // badge
    [
        /* rest */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(ToneTint, 1.0)), light: None, layers: [None, None], border: Some(t(ToneTintEdge, 1.0)), border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(ToneWord, 1.0), icon: None, shadow: [None, None] },
    ],
    // button-on-bar
    [
        /* rest */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T2, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: None, light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: None, light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(T3, 0.45), icon: None, shadow: [None, None] },
        /* on */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: None, light: None, layers: [Some(t(Tone, 1.0)), Some(t(Hover, 1.0))], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: None, light: None, layers: [Some(t(ToneQuiet, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 0.0, height: 0.0, ink: t(Tone, 0.45), icon: None, shadow: [None, None] },
    ],
    // fader-track
    [
        /* rest */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [Some(t(Hover, 1.0)), None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(Track, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 4.0, height: 0.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
    // fader-thumb
    [
        /* rest */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 14.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* hover */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 18.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* press */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 18.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* disabled */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 14.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 14.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-hover */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 14.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-press */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 14.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
        /* on-disabled */ Style { fill: Some(t(T1, 1.0)), light: None, layers: [None, None], border: None, border_width: 1.0, top: None, mark: None, opacity: 1.0, weight: 500, width: 14.0, height: 2.0, ink: t(T1, 1.0), icon: None, shadow: [None, None] },
    ],
];
