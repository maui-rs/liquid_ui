use crate::{
    Glass, GlassSettings, Material,
    optics::{Lens, Paint, SHADOW},
};
use maui::{
    AnyElement, App, Bounds, Div, ElementId, Pixels, RenderImage, Window, canvas, div, prelude::*,
    px, ui,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// Scope lighting, motion and accessibility preferences to a subtree.
/// Surfaces outside a scene use system preferences and default lighting.
#[derive(maui::IntoElement, Default)]
pub struct GlassScene {
    settings: Option<GlassSettings>,
    theme: Option<crate::GlassTheme>,
    content: Vec<AnyElement>,
}
impl GlassScene {
    pub fn theme(mut self, theme: crate::GlassTheme) -> Self {
        self.theme = Some(theme);
        self
    }
    pub fn new() -> Self {
        Self::default()
    }
    pub fn settings(mut self, settings: GlassSettings) -> Self {
        self.settings = Some(settings);
        self
    }
}
impl ParentElement for GlassScene {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(items)
    }
}
impl RenderOnce for GlassScene {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme.unwrap_or_else(|| crate::GlassTheme::current(w));
        ui::scope(
            self.settings
                .unwrap_or_else(|| GlassSettings::current(w, cx)),
            ui::scope(
                theme,
                div()
                    .size_full()
                    .relative()
                    .overflow_hidden()
                    .text_color(theme.foreground)
                    .children(self.content),
            ),
        )
    }
}

struct Cached {
    paint: Paint,
    image: Arc<RenderImage>,
    filter: Option<maui::BackdropFilter>,
}

#[derive(Default)]
struct Cache(RefCell<Option<Cached>>);

impl Cache {
    fn paint(&self, paint: Paint, bounds: Bounds<Pixels>, w: &mut Window) {
        let mut cached = self.0.borrow_mut();
        if cached.as_ref().is_none_or(|c| c.paint != paint) {
            let reuse = cached
                .as_ref()
                .filter(|c| paint.same_field(&c.paint))
                .and_then(|c| c.filter.as_ref());
            let Some((image, filter)) = paint.render_with_field(reuse) else {
                return;
            };
            if let Some(old) = cached.replace(Cached {
                paint,
                image,
                filter,
            }) {
                let _ = w.drop_image(old.image);
            }
        }
        let clip = bounds;
        let bounds = bounds.dilate(px(SHADOW));
        if let Some(c) = cached.as_ref() {
            if let Some(filter) = c.filter.as_ref() {
                w.with_content_mask(Some(maui::ContentMask { bounds: clip }), |w| {
                    w.paint_backdrop(bounds, filter.clone())
                });
            }
            let _ = w.paint_image(
                bounds,
                bounds,
                Default::default(),
                c.image.clone(),
                0,
                false,
            );
        }
    }
}

pub(crate) struct Layer {
    pub id: ElementId,
    pub glass: Glass,
    pub pressure: f32,
    pub fill: Option<(f32, bool, bool)>,
    pub interactive: bool,
    pub shapes: Vec<Lens>,
    pub spacing: f32,
}
impl Layer {
    pub fn new(id: ElementId, glass: Glass) -> Self {
        Self {
            id,
            glass,
            pressure: 0.,
            fill: None,
            interactive: false,
            shapes: Vec::new(),
            spacing: 0.,
        }
    }
    pub fn element(self, w: &mut Window, cx: &mut App) -> AnyElement {
        if self.glass.material() == Material::Identity {
            return div().absolute().into_any_element();
        }
        let cache = w
            .use_keyed_state((self.id, "optics"), cx, |_, _| Rc::new(Cache::default()))
            .read(cx)
            .clone();
        let settings = GlassSettings::current(w, cx);
        canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                if width <= 0. || height <= 0. {
                    return;
                }
                let cursor = w.mouse_position();
                let pointer = (self.interactive
                    && !settings.reduce_motion
                    && !settings.reduce_transparency
                    && !settings.high_contrast
                    && bounds.contains(&cursor))
                .then(|| {
                    let p = cursor - bounds.origin;
                    [f32::from(p.x).round(), f32::from(p.y).round()]
                });
                let shapes = if self.shapes.is_empty() {
                    vec![{
                        let mut l = Lens::full(width, height, self.glass.radius);
                        // Keep wide controls from shrinking by tens of pixels.
                        let inset = (width.min(height) * 0.033).min(3.5) * self.pressure;
                        l.half = l.half.map(|v| (v - inset).max(0.));
                        l
                    }]
                } else {
                    self.shapes
                };
                let paint = Paint {
                    size: [width, height],
                    scale: w.scale_factor().max(1.),
                    glass: self.glass,
                    settings,
                    shapes,
                    fill: self.fill,
                    spacing: self.spacing,
                    pressure: self.pressure,
                    pointer,
                };
                cache.paint(paint, bounds, w);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

/// Place arbitrary content above a single glass surface. Set dimensions using MAUI's
/// normal styling methods, or let the children determine the size.
#[derive(maui::IntoElement)]
pub struct GlassSurface {
    id: ElementId,
    glass: Glass,
    root: Div,
    children: Vec<AnyElement>,
    interactive: bool,
}
impl GlassSurface {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            glass: Glass::regular(),
            root: div().relative(),
            children: vec![],
            interactive: false,
        }
    }
    pub fn glass(mut self, glass: Glass) -> Self {
        self.glass = glass;
        self
    }
    pub fn interactive(mut self, yes: bool) -> Self {
        self.interactive = yes;
        self
    }
}
impl Styled for GlassSurface {
    fn style(&mut self) -> &mut maui::StyleRefinement {
        self.root.style()
    }
}
impl ParentElement for GlassSurface {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(items)
    }
}
impl RenderOnce for GlassSurface {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut layer = Layer::new(self.id.clone(), self.glass);
        layer.interactive = self.interactive;
        self.root
            .id(self.id)
            .when(self.interactive, |el| {
                el.on_mouse_move(|_, w, _| w.refresh())
                    .on_hover(|_, w, _| w.refresh())
            })
            .child(layer.element(w, cx))
            .children(self.children)
    }
}

/// A rounded rectangle in a container's local coordinates. The identifier
/// preserves position and curvature as the geometry changes.
#[derive(Clone)]
pub struct GlassShape {
    id: ElementId,
    lens: Lens,
}
impl GlassShape {
    pub fn circle(id: impl Into<ElementId>, x: f32, y: f32, radius: f32) -> Self {
        let r = radius.max(0.);
        Self {
            id: id.into(),
            lens: Lens {
                center: [x, y],
                half: [r, r],
                radius: r,
            },
        }
    }
    pub fn rect(
        id: impl Into<ElementId>,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
    ) -> Self {
        let mut lens = Lens::full(width.max(0.), height.max(0.), radius.max(0.));
        lens.center[0] += x;
        lens.center[1] += y;
        Self {
            id: id.into(),
            lens,
        }
    }
}

/// How shapes enter and leave a container. Stable IDs retain spring velocity.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum GlassTransition {
    /// Join a nearby lens when inserting or removing a shape.
    #[default]
    MatchedGeometry,
    /// Grow or shrink a lens around its own center.
    Materialize,
    /// Update immediately.
    Identity,
}

/// Render multiple shapes in one optical pass. The surfaces share normals and
/// refraction across the joined boundary. Content is painted once above them.
#[derive(maui::IntoElement)]
pub struct GlassContainer {
    id: ElementId,
    glass: Glass,
    spacing: f32,
    shapes: Vec<GlassShape>,
    children: Vec<AnyElement>,
    root: Div,
    transition: GlassTransition,
    interactive: bool,
}
impl GlassContainer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            glass: Glass::regular(),
            spacing: 24.,
            shapes: vec![],
            children: vec![],
            root: div().relative(),
            transition: Default::default(),
            interactive: true,
        }
    }
    pub fn glass(mut self, glass: Glass) -> Self {
        self.glass = glass;
        self
    }
    pub fn spacing(mut self, value: f32) -> Self {
        self.spacing = value.max(0.);
        self
    }
    pub fn shape(mut self, shape: GlassShape) -> Self {
        self.shapes.push(shape);
        self
    }
    pub fn animated(mut self, value: bool) -> Self {
        self.transition = if value {
            GlassTransition::MatchedGeometry
        } else {
            GlassTransition::Identity
        };
        self
    }
    pub fn transition(mut self, transition: GlassTransition) -> Self {
        self.transition = transition;
        self
    }
    pub fn interactive(mut self, yes: bool) -> Self {
        self.interactive = yes;
        self
    }
}
impl ParentElement for GlassContainer {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(items)
    }
}
impl Styled for GlassContainer {
    fn style(&mut self) -> &mut maui::StyleRefinement {
        self.root.style()
    }
}
// A vanished shape stays in the keyed state only until its exit completes.
fn collapsed(lens: Lens, others: &[GlassShape], transition: GlassTransition, spacing: f32) -> Lens {
    let mut center = lens.center;
    let mut best = f32::INFINITY;
    if transition == GlassTransition::MatchedGeometry {
        for candidate in others {
            let b = candidate.lens;
            let dx = (lens.center[0] - b.center[0]).abs();
            let dy = (lens.center[1] - b.center[1]).abs();
            let gap = (dx - lens.half[0] - b.half[0])
                .max(0.)
                .hypot((dy - lens.half[1] - b.half[1]).max(0.));
            let distance = dx.hypot(dy);
            if gap <= spacing && distance < best {
                best = distance;
                center = b.center;
            }
        }
    }
    Lens {
        center,
        half: [0., 0.],
        radius: 0.,
    }
}
impl RenderOnce for GlassContainer {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let settings = GlassSettings::current(w, cx);
        let motion = settings
            .motion()
            .filter(|_| self.transition != GlassTransition::Identity);
        let mut layer = Layer::new(self.id.clone(), self.glass);
        layer.spacing = self.spacing;
        layer.interactive = self.interactive;
        let history = w
            .use_keyed_state((self.id.clone(), "lenses"), cx, |_, _| {
                Rc::new(RefCell::new(None::<Vec<GlassShape>>))
            })
            .read(cx)
            .clone();
        let previous = history.borrow_mut().take();
        let mut next = Vec::new();
        w.with_id(self.id.clone(), |w| {
            let mut animate = |s: &GlassShape, from: Lens, to: Lens, exiting: bool| {
                let mut sample = |key: &'static str, a, b| {
                    ui::spring_value_from((s.id.clone(), key), a, b, motion, w, cx)
                };
                let lens = Lens {
                    center: [
                        sample("x", from.center[0], to.center[0]),
                        sample("y", from.center[1], to.center[1]),
                    ],
                    half: [
                        sample("w", from.half[0], to.half[0]).max(0.),
                        sample("h", from.half[1], to.half[1]).max(0.),
                    ],
                    radius: sample("r", from.radius, to.radius).max(0.),
                };
                let visible = lens.half[0] > 0.01 && lens.half[1] > 0.01;
                if visible {
                    layer.shapes.push(lens);
                }
                if !exiting || visible {
                    next.push(s.clone());
                }
            };
            for s in &self.shapes {
                let from = match previous.as_deref() {
                    Some(old) if motion.is_some() && !old.iter().any(|x| x.id == s.id) => {
                        collapsed(s.lens, old, self.transition, self.spacing)
                    }
                    _ => s.lens,
                };
                animate(s, from, s.lens, false);
            }
            if let Some(old) = previous
                && motion.is_some()
            {
                for s in old
                    .iter()
                    .filter(|s| !self.shapes.iter().any(|x| x.id == s.id))
                {
                    let to = collapsed(s.lens, &self.shapes, self.transition, self.spacing);
                    animate(s, s.lens, to, true);
                }
            }
        });
        *history.borrow_mut() = Some(next);
        let draw = !layer.shapes.is_empty();
        self.root
            .id(self.id)
            .when(draw && self.interactive && !settings.reduce_motion, |el| {
                el.on_mouse_move(|_, w, _| w.refresh())
                    .on_hover(|_, w, _| w.refresh())
            })
            .when(draw, |el| el.child(layer.element(w, cx)))
            .children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insertion_uses_nearest_lens_within_spacing_only() {
        let added = GlassShape::circle("a", 50., 20., 10.);
        let other = [
            GlassShape::circle("b", 10., 20., 10.),
            GlassShape::circle("c", 74., 20., 10.),
        ];
        assert_eq!(
            collapsed(added.lens, &other, GlassTransition::MatchedGeometry, 5.).center,
            [74., 20.]
        );
        assert_eq!(
            collapsed(added.lens, &other, GlassTransition::MatchedGeometry, 3.).center,
            added.lens.center
        );
        assert_eq!(
            collapsed(added.lens, &other, GlassTransition::Materialize, 30.).center,
            added.lens.center
        );
    }
}
