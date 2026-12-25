//! Liquid Glass materials and accessible MAUI controls.
//!
//! Glass samples the content already painted behind each control. No image or
//! background registration is needed. [GlassScene] optionally scopes preferences
//! such as light direction, transparency, and motion to a subtree.
//!
//! Keep the value in the view. Components accept the current value on every
//! render and report user edits through a callback.
//!
//! ```
//! use liquid_ui::{GlassList, GlassSlider, GlassSwitch};
//! use maui::{Context, Window, prelude::*};
//!
//! #[derive(Default)]
//! struct Audio {
//!     muted: bool,
//!     volume: f64,
//! }
//!
//! impl Render for Audio {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         GlassList::new("settings", "Audio").form()
//!             .child(GlassSwitch::new("mute", "Mute", self.muted,
//!                 cx.processor(|view, muted, _, cx| {
//!                     view.muted = muted;
//!                     cx.notify()
//!                 })))
//!             .child(GlassSlider::new("volume", "Volume", self.volume,
//!                 cx.processor(|view, volume, _, cx| {
//!                     view.volume = volume;
//!                     cx.notify()
//!                 })).disabled(self.muted))
//!     }
//! }
//! ```
//!
//! Present [GlassPanel] or push [GlassPage] from an action. Return a typed
//! result with [Response::finish] or cancel with [Response::dismiss].
//!
//! ```
//! use liquid_ui::{GlassButton, GlassPanel};
//! use maui::{App, Window};
//!
//! fn show_options(window: &mut Window, cx: &mut App) {
//!     GlassPanel::sheet("appearance", "Appearance")
//!         .detents([0.4, 0.8])
//!         .show(window, cx, |response, _, _| {
//!             GlassButton::new("done", "Done", move |_, window, _| {
//!                 response.finish((), window);
//!             }).prominent()
//!         })
//!         .detach();
//! }
//! ```

mod collections;
mod controls;
mod data;
mod feedback;
mod fields;
mod motion;
mod navigation;
mod optics;
mod pickers;
mod presentation;
mod scene;
mod search;
mod sheet;
#[cfg(test)]
mod tests;
pub use collections::*;
pub use controls::*;
pub use data::*;
pub use feedback::*;
pub use fields::*;
pub use jiff::civil::{Date, Time};
pub use maui::ui::{PageProgress, RouteStack, Suggestions, ValueRange};
pub use maui::ui::{Presentation, Response, Selection, TextController, TextEditingValue};
use maui::{App, Rgba, SpringConfig, Window, rgba};
pub use navigation::*;
pub use pickers::*;
pub use presentation::*;
pub use scene::{GlassContainer, GlassScene, GlassShape, GlassSurface, GlassTransition};
pub use search::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Material {
    /// Frosted, with a dark veil to keep light foregrounds legible.
    #[default]
    Regular,
    /// More of the image comes through. Best for imagery and large symbols.
    Clear,
    /// Content only.
    Identity,
}

/// Material parameters. Lengths are in logical pixels. A tint's alpha sets
/// its strength so that foreground colors remain independent of the lens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glass {
    material: Material,
    tint: Rgba,
    blur: f32,
    refraction: f32,
    dispersion: f32,
    shine: f32,
    magnification: f32,
    pub(crate) radius: f32,
}

impl Default for Glass {
    fn default() -> Self {
        Self::regular()
    }
}
impl Glass {
    pub fn regular() -> Self {
        Self {
            material: Material::Regular,
            tint: rgba(0),
            blur: 16.,
            refraction: 1.65,
            dispersion: 0.055,
            shine: 1.,
            magnification: 1.015,
            radius: 32.,
        }
    }
    pub fn clear() -> Self {
        Self {
            material: Material::Clear,
            blur: 0.6,
            magnification: 1.04,
            ..Self::regular()
        }
    }
    pub fn identity() -> Self {
        Self {
            material: Material::Identity,
            ..Self::regular()
        }
    }
    pub fn material(self) -> Material {
        self.material
    }
    pub fn tint(mut self, value: impl Into<Rgba>) -> Self {
        self.tint = value.into();
        self
    }
    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = radius.max(0.);
        self
    }
    /// A circle in square bounds.
    pub fn capsule(self) -> Self {
        self.rounded(f32::MAX)
    }
    pub fn blur(mut self, value: f32) -> Self {
        self.blur = value.clamp(0., 96.);
        self
    }
    pub fn refraction(mut self, value: f32) -> Self {
        self.refraction = value.clamp(0., 4.);
        self
    }
    pub fn dispersion(mut self, value: f32) -> Self {
        self.dispersion = value.clamp(0., 0.3);
        self
    }
    pub fn shine(mut self, value: f32) -> Self {
        self.shine = value.clamp(0., 3.);
        self
    }
    pub fn magnification(mut self, value: f32) -> Self {
        self.magnification = value.clamp(0.25, 6.);
        self
    }
}

/// Scene-wide preferences. The system can also require reduced motion,
/// reduced transparency or high contrast.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassSettings {
    pub high_contrast: bool,
    pub reduce_transparency: bool,
    pub reduce_motion: bool,
    /// Direction of the principal specular highlight.
    pub light: [f32; 2],
    pub spring: SpringConfig,
}
impl Default for GlassSettings {
    fn default() -> Self {
        Self {
            high_contrast: false,
            reduce_transparency: false,
            reduce_motion: false,
            light: [-0.48, -0.88],
            spring: SpringConfig::new(460., 34., 1.),
        }
    }
}
impl GlassSettings {
    pub fn current(w: &Window, cx: &App) -> Self {
        let mut prefs = w.inherited::<Self>().copied().unwrap_or_default();
        prefs.reduce_motion |= w.system_preferences().reduce_motion || cx.reduce_motion();
        prefs.reduce_transparency |= w.system_preferences().reduce_transparency;
        prefs.high_contrast |= w.system_preferences().high_contrast;
        prefs
    }
    pub(crate) fn motion(self) -> Option<SpringConfig> {
        (!self.reduce_motion).then_some(self.spring)
    }
}

/// Shared control colors. An inner scene can override its parent's palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassTheme {
    pub foreground: Rgba,
    pub secondary: Rgba,
    pub accent: Rgba,
    pub destructive: Rgba,
    pub selected: Rgba,
    pub separator: Rgba,
}
impl Default for GlassTheme {
    fn default() -> Self {
        Self {
            foreground: rgba(0xffffffff),
            secondary: rgba(0xecf2ffdc),
            accent: rgba(0x087cfbf5),
            destructive: rgba(0xd52b34fa),
            selected: rgba(0xffffff40),
            separator: rgba(0xffffff38),
        }
    }
}
impl GlassTheme {
    pub fn current(w: &Window) -> Self {
        w.inherited::<Self>().copied().unwrap_or_default()
    }
}

fn row() -> maui::Div {
    use maui::prelude::*;
    maui::div().flex().items_center()
}
fn column() -> maui::Div {
    use maui::prelude::*;
    maui::div().flex().flex_col()
}
pub(crate) fn focus(s: maui::StyleRefinement) -> maui::StyleRefinement {
    use maui::prelude::*;
    // A focus ring must never change the size or alignment of a control.
    s.shadow(vec![
        maui::BoxShadow::new(maui::px(0.), maui::px(0.), maui::rgb(0xffffff).into())
            .spread_radius(maui::px(2.))
            .inset(),
    ])
}
