//! The widget kit of Lumora for [lumora-iced](https://crates.io/crates/lumora-iced), a fork of iced 0.14: parts
//! (buttons, knobs, sliders, fields, meters…), their states, light, motion and the look they take
//! their colours, sizes and fonts from.
//!
//! The look is data: [`scheme::Palette`] (tokens, materials, fonts) and [`scheme::Options`] build a
//! [`scheme::Look`] that the application sets for the window thread; parts read it while they draw.
//! Sizes come from one table, [`standard`], with Tailwind names where the web has the same idea.
//! Time comes from one clock per window, [`motion`]; light and glow from [`light`] and
//! `lumora-fx`.
//!
//! The crate has no words of an interface: labels are given by the application.
//!
//! # Features
//!
//! `wgpu`, `tiny-skia`, `thread-pool` (iced's renderers and executor), `crisp`, `web-colors` and
//! `advanced-shaping` (iced's, on for the whole application) are in `default`. `inspect` adds the
//! `inspect` module (off by default); `testing` adds `testing` and `headless` the finding of
//! parts by their [`meaning`]. The API is the same in debug and release builds.

#![warn(missing_docs)]

// A test may draw an example, which names the kit as a program does.
#[cfg(test)]
extern crate self as lumora_kit;

pub mod autoscroll;
pub mod blend;
pub mod body;
pub mod canvas;
pub mod cast;
pub mod chosen;
pub mod click;
pub mod date;
mod edge;
pub mod filter;
pub mod finish;
pub mod focus;
mod follow;
pub mod fonts;
pub mod form;
pub mod glide;
pub mod gradient;
pub mod hand;
pub mod icon;
#[cfg(feature = "inspect")]
pub mod inspect;
// The ink of a place: the ink function and the look table; the inventory and the contrast
// table are for tests.
pub mod ink;
pub mod keyframes;
pub mod keys;
pub mod layer;
pub mod lazy_list;
pub mod light;
pub mod material;
pub mod meaning;
pub mod measure;
#[cfg(test)]
mod measured;
pub mod motion;
pub mod oklch;
mod outset;
pub mod parts;
mod pointer;
pub mod query;
pub mod reach;
mod recede;
pub mod reorder;
pub mod reveal;
mod ripple;
pub mod scheme;
pub mod slide;
mod snapped;
pub mod standard;
pub mod state;
mod stateful;
pub mod style;
// Tests of an application: a window without a window, a choice of look, frozen clocks, a mouse.
// Stable inside 0.4.x; the other hooks that `testing` turns on are `#[doc(hidden)]`.
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod text;
pub mod theme;
pub mod themes;
pub mod tip;
pub mod transition;
mod typed;
pub mod unfold;
pub mod value;
pub mod value_keys;
pub mod wheel;

/// The examples of the README are built with the doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

/// The same for the guide for those who come from the web.
#[cfg(doctest)]
#[doc = include_str!("../FROM_CSS.md")]
struct FromCss;
