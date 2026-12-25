//! Non-blocking status, progress and placeholder content.
use crate::{Glass, GlassSettings, GlassSurface, GlassTheme, column, row};
use maui::{
    AnyElement, App, ElementId, Role, SharedString, Window, div, prelude::*, px, relative, ui,
};

/// A determinate progress bar, or a spinner when the duration is unknown.
#[derive(maui::IntoElement)]
pub struct GlassProgress {
    id: ElementId,
    label: SharedString,
    value: Option<f32>,
    show_value: bool,
}
impl GlassProgress {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, fraction: f32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: Some(if fraction.is_nan() {
                0.
            } else {
                fraction.clamp(0., 1.)
            }),
            show_value: true,
        }
    }
    pub fn indeterminate(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            value: None,
            ..Self::new(id, label, 0.)
        }
    }
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }
}
impl RenderOnce for GlassProgress {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let settings = GlassSettings::current(w, cx);
        let t = GlassTheme::current(w);
        let mut root = column()
            .id(self.id.clone())
            .role(Role::ProgressIndicator)
            .aria_label(self.label.clone())
            .text_color(t.foreground)
            .w_full()
            .flex_none()
            .gap(px(7.));
        if let Some(f) = self.value {
            let visible =
                ui::spring_value((self.id, "value"), f, settings.motion(), w, cx).clamp(0., 1.);
            let percent = format!("{:.0}%", f * 100.);
            root = root
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(1.)
                .aria_numeric_value(f as f64)
                .aria_value(percent)
                .child(
                    row()
                        .justify_between()
                        .child(div().flex_1().min_w_0().child(self.label))
                        .when(self.show_value, |el| {
                            el.child(format!("{:.0}%", visible * 100.))
                        }),
                )
                .child(
                    GlassSurface::new("progress")
                        .glass(Glass::regular().capsule())
                        .w_full()
                        .h(px(9.))
                        .flex()
                        .child(
                            div()
                                .rounded_full()
                                .h_full()
                                .w(relative(visible))
                                .bg(t.foreground),
                        ),
                );
        } else {
            let start = w.use_keyed_state((self.id, "spinner"), cx, |_, cx| {
                cx.background_executor().now()
            });
            let elapsed = cx
                .background_executor()
                .now()
                .saturating_duration_since(*start.read(cx))
                .as_secs_f32();
            let phase = if settings.reduce_motion {
                0.
            } else {
                w.request_animation_frame();
                (elapsed * 12.) % 10.
            };
            let spinner = div()
                .relative()
                .size(px(24.))
                .flex_none()
                .children((0..10).map(|i| {
                    let angle = std::f32::consts::TAU * i as f32 / 10.;
                    let distance = (phase - i as f32).rem_euclid(10.);
                    let intensity = if distance <= 9. {
                        1. - distance * 0.09
                    } else {
                        0.19 + (distance - 9.) * 0.81
                    };
                    div()
                        .absolute()
                        .size(px(4.))
                        .rounded_full()
                        .left(px(10. + 9. * angle.sin()))
                        .top(px(10. - 9. * angle.cos()))
                        .bg(t.foreground)
                        .opacity(intensity)
                }));
            root = root.child(
                row()
                    .gap(px(10.))
                    .child(spinner)
                    .child(div().flex_1().min_w_0().child(self.label)),
            );
        }
        root
    }
}

/// Short counts or text associated with a control.
#[derive(maui::IntoElement)]
pub struct GlassBadge {
    label: SharedString,
    color: Option<maui::Rgba>,
}
impl GlassBadge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            color: None,
        }
    }
    pub fn color(mut self, color: impl Into<maui::Rgba>) -> Self {
        self.color = Some(color.into());
        self
    }
}
impl RenderOnce for GlassBadge {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        row()
            .min_w(px(22.))
            .min_h(px(22.))
            .justify_center()
            .flex_none()
            .rounded_full()
            .px(px(7.))
            .bg(self.color.unwrap_or(t.destructive))
            .text_color(t.foreground)
            .font_weight(maui::FontWeight::SEMIBOLD)
            .text_size(px(13.))
            .child(self.label)
    }
}

/// Explain missing content and optionally offer a recovery action.
#[derive(maui::IntoElement)]
pub struct GlassEmptyState {
    id: ElementId,
    title: SharedString,
    message: SharedString,
    icon: Option<AnyElement>,
    action: Option<AnyElement>,
}
impl GlassEmptyState {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            message: message.into(),
            icon: None,
            action: None,
        }
    }
    pub fn icon(mut self, v: impl IntoElement) -> Self {
        self.icon = Some(v.into_any_element());
        self
    }
    pub fn action(mut self, v: impl IntoElement) -> Self {
        self.action = Some(v.into_any_element());
        self
    }
}
impl RenderOnce for GlassEmptyState {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        column()
            .id(self.id)
            .role(Role::Group)
            .items_center()
            .gap(px(10.))
            .p(px(18.))
            .text_color(t.foreground)
            .children(self.icon)
            .child(
                div()
                    .id("heading")
                    .role(Role::Heading)
                    .font_weight(maui::FontWeight::SEMIBOLD)
                    .text_size(px(20.))
                    .child(self.title),
            )
            .child(
                div()
                    .text_color(t.secondary)
                    .text_center()
                    .child(self.message),
            )
            .children(self.action)
    }
}

/// A non-modal status message. Only the front item in the window queue runs its timer.
pub struct GlassNotice {
    message: SharedString,
    duration: std::time::Duration,
}
struct Expiry {
    _task: maui::Task<()>,
}
impl GlassNotice {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
            duration: std::time::Duration::from_secs(3),
        }
    }
    pub fn duration(mut self, duration: std::time::Duration) -> Self {
        self.duration = duration;
        self
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> ui::Presentation<()> {
        w.enqueue_notice(cx, move |done, w, cx| {
            let motion = GlassSettings::current(w, cx).motion();
            let f = done.transition(motion, motion, w, cx);
            let delay = self.duration;
            let timer = done.clone();
            w.use_keyed_state("notice-expiry", cx, move |w, cx| Expiry {
                _task: cx.spawn_in(w, async move |this, cx| {
                    cx.background_executor().timer(delay).await;
                    let _ = this.update_in(cx, |_, w, _| {
                        timer.dismiss(w);
                    });
                }),
            });
            let bounds = w.notice_bounds();
            let layout = w.layout_viewport_bounds();
            let content = GlassSurface::new("notice")
                .glass(Glass::regular().rounded(23.).tint(maui::rgba(0x112036a4)))
                .max_w((bounds.size.width - px(24.)).max(px(0.)).min(px(470.)))
                .px(px(18.))
                .py(px(13.))
                .opacity(f)
                .child(
                    div()
                        .id("message")
                        .role(Role::Status)
                        .aria_label(self.message.clone())
                        .child(self.message.clone()),
                );
            row()
                .absolute()
                .justify_center()
                .left(bounds.left() - layout.left())
                .w(bounds.size.width)
                .bottom(layout.bottom() - bounds.bottom() + px(16. * f))
                .child(content)
        })
    }
}

/// A read-only meter. The reported value uses the supplied units rather than
/// a percentage of the gauge's sweep.
#[derive(maui::IntoElement)]
pub struct GlassGauge {
    id: ElementId,
    label: SharedString,
    value: f64,
    min: f64,
    max: f64,
    size: f32,
    display: Option<SharedString>,
    tint: Option<maui::Rgba>,
}
impl GlassGauge {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            min: 0.,
            max: 1.,
            size: 112.,
            display: None,
            tint: None,
        }
    }
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    pub fn diameter(mut self, size: f32) -> Self {
        self.size = size.clamp(64., 600.);
        self
    }
    pub fn value_label(mut self, value: impl Into<SharedString>) -> Self {
        self.display = Some(value.into());
        self
    }
    pub fn tint(mut self, tint: impl Into<maui::Rgba>) -> Self {
        self.tint = Some(tint.into());
        self
    }
}
impl RenderOnce for GlassGauge {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = GlassTheme::current(w);
        let tint = self.tint.unwrap_or(theme.accent);
        let range = ui::ValueRange::new(self.min, self.max);
        let v = range.normalize(self.value);
        let value = self.display.unwrap_or_else(|| v.to_string().into());
        let fraction = ui::spring_value(
            (self.id.clone(), "meter"),
            range.fraction(v),
            GlassSettings::current(w, cx).motion(),
            w,
            cx,
        )
        .clamp(0., 1.);
        let arc = maui::canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let size = f32::from(bounds.size.width.min(bounds.size.height));
                let stroke = (size * 0.072).max(2.);
                let radius = size * 0.4;
                for (amount, color) in [(1., theme.separator), (fraction, tint)] {
                    if amount <= 0. {
                        continue;
                    }
                    let mut path = maui::PathBuilder::stroke(px(stroke)).with_style(
                        maui::PathStyle::Stroke(maui::StrokeOptions {
                            line_width: stroke,
                            line_cap: maui::LineCap::Round,
                            line_join: maui::LineJoin::Round,
                            ..Default::default()
                        }),
                    );
                    let n = (radius * amount * 2.).ceil().max(2.) as usize;
                    for i in 0..=n {
                        let angle =
                            std::f32::consts::PI * (0.75 + 1.5 * amount * i as f32 / n as f32);
                        let point = bounds.center()
                            + maui::point(px(radius * angle.cos()), px(radius * angle.sin()));
                        if i == 0 {
                            path.move_to(point)
                        } else {
                            path.line_to(point)
                        }
                    }
                    if let Ok(path) = path.build() {
                        w.paint_path(path, color);
                    }
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        column()
            .id(self.id)
            .role(Role::Meter)
            .aria_label(self.label.clone())
            .aria_value(value.clone())
            .aria_numeric_value(v)
            .aria_min_numeric_value(self.min)
            .aria_max_numeric_value(self.max)
            .gap(px(3.))
            .items_center()
            .flex_none()
            .text_color(theme.foreground)
            .child(
                GlassSurface::new("meter")
                    .glass(Glass::regular().capsule())
                    .size(px(self.size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(arc)
                    .child(
                        div()
                            .max_w(relative(0.65))
                            .truncate()
                            .font_weight(maui::FontWeight::SEMIBOLD)
                            .child(value),
                    ),
            )
            .child(div().text_size(px(13.)).child(self.label))
    }
}
