//! A sheet tracks its top edge while dragging. For natural heights the
//! spring represents an offset from layout, for detents it represents height.
use crate::{GlassSettings, GlassSurface, GlassTheme, row};
use maui::{
    App, Axis, DragConstraint, ElementId, Pixels, TouchPhase, Window, div, prelude::*, px, ui,
};
use std::rc::Rc;

#[derive(Default)]
struct Movement {
    index: usize,
    origin: Option<f32>,
    track: Option<ui::SpringTrack>,
    speed: ui::DragVelocity,
}

#[derive(Clone, Default)]
pub(crate) struct Sheet {
    stops: Rc<[f32]>,
    pub draggable: bool,
}
impl Sheet {
    pub fn detents(&mut self, heights: impl IntoIterator<Item = f32>) {
        let mut stops: Vec<_> = heights
            .into_iter()
            .filter(|v| *v > 0. && *v <= 1.)
            .collect();
        stops.sort_by(f32::total_cmp);
        stops.dedup();
        self.stops = stops.into();
    }
    pub fn layout<T: 'static>(
        &self,
        panel: GlassSurface,
        id: ElementId,
        limit: Pixels,
        done: ui::Response<T>,
        w: &mut Window,
        cx: &mut App,
    ) -> GlassSurface {
        let motion = GlassSettings::current(w, cx).motion();
        let available = f32::from(limit);
        let state = w.use_keyed_state((id.clone(), "detent"), cx, |_, _| Movement::default());
        let min = self.stops.first().map(|v| v * available);
        let y = state.update(cx, |s, cx| {
            let goal = self.stops.get(s.index).map_or(0., |v| v * available);
            let track = s.track.get_or_insert_with(|| ui::SpringTrack::new(goal));
            if s.origin.is_some() {
                track.state().position
            } else {
                track.sample(goal, motion, w, cx)
            }
        });
        let height = min.map(|v| px(y.clamp(v, available)));
        let offset = (height.map_or(0., f32::from) - y).max(0.);
        let panel = panel.when_some(height, |el, h| el.h(h)).top(px(offset));
        if !self.draggable {
            return panel;
        }
        let stops = self.stops.clone();
        let theme = GlassTheme::current(w);
        let grip = ui::drag_region(
            (id, "grip"),
            w,
            cx,
            |bounds, p| {
                (p.y - bounds.top() < px(42.)).then_some(DragConstraint::Axis(Axis::Vertical))
            },
            move |event, bounds, w, cx| {
                let drag = f32::from(event.position.y - event.start_position.y);
                let extent = f32::from(bounds.size.height);
                let dismiss = state.update(cx, |state, cx| {
                    let start = *state.origin.get_or_insert(y);
                    let y = start - drag;
                    let height = if let Some(max) = stops.last() {
                        let stop = max * available;
                        // Resist pulling beyond the highest stop, within the safe area.
                        (y.min(stop) + (y - stop).max(0.) * 0.3).clamp(-extent, available)
                    } else {
                        y.clamp(-extent, 0.)
                    };
                    let velocity = state
                        .speed
                        .sample(cx.background_executor().now(), height)
                        .clamp(-4. * available, 4. * available);
                    let track = state
                        .track
                        .get_or_insert_with(|| ui::SpringTrack::new(height));
                    track.set(
                        height,
                        if event.phase == TouchPhase::Ended {
                            velocity
                        } else {
                            0.
                        },
                    );
                    cx.notify();
                    if event.phase == TouchPhase::Moved {
                        return false;
                    }
                    state.speed = Default::default();
                    state.origin = None;
                    if event.phase != TouchPhase::Ended {
                        return false;
                    }
                    let projected = height + velocity * 0.12;
                    let threshold = min.map_or(-extent * 0.38, |v| v * 0.56);
                    if projected < threshold {
                        return true;
                    }
                    if let Some(index) = nearest(&stops, projected, available) {
                        state.index = index
                    }
                    false
                });
                if dismiss && done.dismiss(w) {
                    // Retain the dragged position throughout the exit animation.
                    state.update(cx, |s, _| s.origin = Some(y));
                }
            },
        );
        panel.child(grip).child(
            row()
                .justify_center()
                .flex_none()
                .child(div().w(px(40.)).h(px(5.)).rounded_full().bg(theme.selected)),
        )
    }
}
fn nearest(stops: &[f32], height: f32, available: f32) -> Option<usize> {
    let distance = |i: usize| (stops[i] * available - height).abs();
    (0..stops.len()).min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
}

#[test]
fn sheet_stops_are_ordered_and_unique() {
    let mut sheet = Sheet::default();
    sheet.detents([f32::NAN, 0., 1., 0.5, 0.5, 1.3, -1.]);
    assert_eq!(&*sheet.stops, &[0.5, 1.]);
    assert_eq!(nearest(&sheet.stops, 720., 800.), Some(1));
    assert_eq!(nearest(&sheet.stops, 500., 800.), Some(0));
    assert_eq!(nearest(&[], 500., 800.), None);
}
