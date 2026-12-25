//! Motion shared by controls. Springs keep their velocity when retargeted.
use crate::GlassSettings;
use maui::{AnyElement, App, ElementId, IntoElement, Rgba, SpringConfig, Window, ui};

impl GlassSettings {
    // Short feedback follows the scene spring, at a higher natural frequency.
    pub(crate) fn response(self) -> Option<SpringConfig> {
        self.motion()
            .map(|s| SpringConfig::new(s.stiffness * 2.25, s.damping * 1.5, s.mass))
    }
}

pub(crate) fn state(id: impl Into<ElementId>, on: bool, w: &mut Window, cx: &App) -> f32 {
    ui::spring_value(
        id,
        u8::from(on) as f32,
        GlassSettings::current(w, cx).response(),
        w,
        cx,
    )
    .clamp(0., 1.)
}

/// Start fully visible. Only a replacement, never a resize or a redraw,
/// should reveal new content.
pub(crate) fn replacement<T: PartialEq + 'static>(
    id: impl Into<ElementId>,
    value: T,
    w: &mut Window,
    cx: &App,
) -> f32 {
    let motion = GlassSettings::current(w, cx).response();
    w.with_global_id(id.into(), |key, w| {
        w.with_element_state_mut::<(T, ui::SpringTrack), _>(key, |slot, w| {
            if let Some((old, track)) = slot.as_mut() {
                if *old != value {
                    *old = value;
                    track.set(0., 0.);
                }
                track.sample(1., motion, w, cx).clamp(0., 1.)
            } else {
                *slot = Some((value, ui::SpringTrack::new(1.)));
                1.
            }
        })
    })
}

pub(crate) fn opacity(mut color: Rgba, amount: f32) -> Rgba {
    color.a *= amount.clamp(0., 1.);
    color
}

/// Keep a closing popup visible without intercepting a click, Back or focus
/// intended for the control underneath it.
pub(crate) fn popup(
    dropdown: ui::Dropdown,
    open: bool,
    dismiss: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    if open {
        dropdown.on_dismiss(dismiss).into_any_element()
    } else {
        ui::inert(dropdown).into_any_element()
    }
}

/// A single stroked chevron rotates without changing the label's line metrics.
pub(crate) fn chevron(angle: f32, color: Rgba) -> impl maui::IntoElement {
    use maui::{PathBuilder, PathStyle, StrokeOptions, canvas, point, prelude::*, px};
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let (sin, cos) = angle.sin_cos();
            let rotate = |x: f32, y: f32| {
                bounds.center() + point(px(x * cos - y * sin), px(x * sin + y * cos))
            };
            let mut path =
                PathBuilder::stroke(px(1.9)).with_style(PathStyle::Stroke(StrokeOptions {
                    line_width: 1.9,
                    line_join: maui::LineJoin::Round,
                    line_cap: maui::LineCap::Round,
                    ..Default::default()
                }));
            path.move_to(rotate(-2.5, -5.));
            path.line_to(rotate(2.5, 0.));
            path.line_to(rotate(-2.5, 5.));
            if let Ok(path) = path.build() {
                w.paint_path(path, color);
            }
        },
    )
    .size(px(16.))
    .flex_none()
}

// Interpolate premultiplied channels so a transparent tint doesn't fade through black.
pub(crate) fn mix(a: Rgba, b: Rgba, amount: f32) -> Rgba {
    if amount <= 0. {
        return a;
    }
    if amount >= 1. {
        return b;
    }
    let x = amount;
    let alpha = a.a + (b.a - a.a) * x;
    if alpha <= 0. {
        return b;
    }
    let t = b.a * x / alpha;
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: alpha,
    }
}

pub(crate) fn tint(id: ElementId, color: Rgba, w: &mut Window, cx: &App) -> Rgba {
    let spring = GlassSettings::current(w, cx).response();
    w.with_global_id((id, "tint").into(), |id, w| {
        w.with_element_state_mut(id, |slot, w| {
            let channels = [
                color.r * color.a,
                color.g * color.a,
                color.b * color.a,
                color.a,
            ];
            let tracks = slot.get_or_insert_with(|| channels.map(ui::SpringTrack::new));
            let [r, g, b, a] =
                std::array::from_fn(|i| tracks[i].sample(channels[i], spring, w, cx));
            if a <= 0. {
                return maui::rgba(0);
            }
            let channel = |c: f32| (c / a).clamp(0., 1.);
            Rgba {
                r: channel(r),
                g: channel(g),
                b: channel(b),
                a: a.min(1.),
            }
        })
    })
}

/// Position is in slots. Stretch is bounded independently of the distance
/// travelled so skipping six rows never produces a six-row highlight.
pub(crate) struct Indicator {
    pub position: f32,
    pub stretch: f32,
}
impl Indicator {
    pub fn sample(id: ElementId, selected: usize, count: usize, w: &mut Window, cx: &App) -> Self {
        let target = selected as f32;
        let last = count.saturating_sub(1) as f32;
        let spring = GlassSettings::current(w, cx).motion();
        w.with_global_id((id, "indicator").into(), |id, w| {
            w.with_element_state_mut(id, |slot, w| {
                let track = slot.get_or_insert_with(|| ui::SpringTrack::new(target));
                let position = track.sample(target, spring, w, cx).clamp(0., last);
                let speed = track.state().velocity.abs();
                let stretch = (speed * 0.009).min(0.10).min(position).min(last - position);
                Self { position, stretch }
            })
        })
    }
}
