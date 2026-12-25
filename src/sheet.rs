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
    height: f32,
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
        let current = state.read(cx);
        let min = self.stops.first().map(|v| v * available);
        let goal = self.stops.get(current.index).map_or(0., |v| v * available);
        let held = current.origin.is_some();
        let y = ui::spring_value(
            (id.clone(), "height"),
            if held { current.height } else { goal },
            motion.filter(|_| !held),
            w,
            cx,
        );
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
                    let velocity = state.speed.sample(cx.background_executor().now(), drag);
                    state.height = (start - drag)
                        .clamp(-extent, if stops.is_empty() { 0. } else { available });
                    cx.notify();
                    if event.phase == TouchPhase::Moved {
                        return false;
                    }
                    state.speed = Default::default();
                    state.origin = None;
                    if event.phase != TouchPhase::Ended {
                        return false;
                    }
                    let projected = state.height - velocity * 0.12;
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
                    state.update(cx, |s, _| s.origin = Some(s.height));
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
