mod catalog;
mod glyph;
use glyph::{Symbol::*, glyph};
use liquid_ui::*;
use maui::{
    Context, Div, FontWeight, ImageDecoder, Window, div, img, prelude::*, px, rgb, rgba, ui,
};
use std::sync::Arc;

const WHITE: u32 = 0xffffff;
const INK: u32 = 0x1b2b40;
fn row() -> Div {
    div().flex().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
const PREVIEW_GAP: f32 = 24.;

fn preview(side_by_side: bool) -> Div {
    if side_by_side {
        row().gap(px(PREVIEW_GAP))
    } else {
        column().items_center().gap(px(15.))
    }
}

fn text(label: impl Into<maui::SharedString>, size: f32) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(size * 1.21))
        .child(label.into())
}
fn heading(label: &'static str) -> Div {
    text(label, 22.)
        .font_weight(FontWeight::SEMIBOLD)
        .mb(px(4.))
}

pub struct AppView {
    catalog: catalog::Catalog,
    wallpaper: Arc<maui::RenderImage>,
    page: usize,
    settings: bool,
    preferences: GlassSettings,
    toggles: [bool; 7],
    levels: [f64; 2],
    fahrenheit: bool,
    variant: usize,
    bend: f64,
    frost: f64,
    light: f64,
    spacing: f64,
    merged: bool,
    dragging_lens: bool,
}
impl Default for AppView {
    fn default() -> Self {
        let image = maui::DefaultImageDecoder
            .decode(
                include_bytes!("../media/tahoe.jpg"),
                None,
                Default::default(),
            )
            .expect("decode Tahoe wallpaper")
            .expect("JPEG decoder");
        Self {
            catalog: Default::default(),
            wallpaper: Arc::new(image),
            page: 0,
            settings: false,
            preferences: Default::default(),
            toggles: [false, true, true, true, false, false, true],
            levels: [0.72, 0.45],
            fahrenheit: false,
            variant: 1,
            bend: 0.58,
            frost: 0.05,
            light: 0.12,
            spacing: 0.57,
            merged: false,
            dragging_lens: false,
        }
    }
}

impl AppView {
    fn header(&self, cx: &Context<Self>) -> impl IntoElement {
        let settings = self.settings;
        row()
            .flex_none()
            .w_full()
            .justify_between()
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        maui::svg()
                            .data(include_bytes!("../media/apple.svg"))
                            .size(px(24.))
                            .text_color(rgb(WHITE))
                            .flex_none(),
                    )
                    .child(text("Liquid UI", 23.).font_weight(FontWeight::SEMIBOLD)),
            )
            .child(
                GlassButton::new(
                    "settings",
                    "Settings",
                    cx.listener(|s, _, _, cx| {
                        s.settings = !s.settings;
                        cx.notify()
                    }),
                )
                .size(px(44.))
                .selected(settings)
                .child(glyph(if settings { Close } else { Settings }, 22., WHITE)),
            )
    }
    fn control(&self, index: usize, size: f32, cx: &Context<Self>) -> GlassButton {
        let label = [
            "Airplane mode",
            "Cellular data",
            "Wi-Fi",
            "Bluetooth",
            "Focus",
            "Flashlight",
            "Rotation lock",
        ][index];
        let on = self.toggles[index];
        let symbol = [
            Airplane,
            Cellular,
            Wifi,
            Bluetooth,
            Moon,
            Torch,
            if on { Lock } else { Open },
        ][index];
        let tint = [
            0xff9523ef, 0x27d765e8, 0x087cfff0, 0x087cfff0, 0x7668fddd, 0xffcb49e9, 0xf6f9fff2,
        ][index];
        let fg = if index == 6 && on { 0xff3153 } else { WHITE };
        let style = if on {
            Glass::regular().tint(rgba(tint))
        } else {
            Glass::regular()
        };
        GlassButton::new(
            label,
            label,
            cx.listener(move |s, _, _, cx| {
                s.toggles[index] = !s.toggles[index];
                cx.notify()
            }),
        )
        .glass(style.capsule())
        .size(px(size))
        .selected(on)
        .child(glyph(symbol, size * 0.42, fg))
    }

    fn weather(&self, tile: f32, cx: &Context<Self>) -> impl IntoElement {
        let far = self.fahrenheit;
        let fs = tile / 185.;
        GlassButton::new(
            "weather",
            "Change temperature unit",
            cx.listener(|s, _, _, cx| {
                s.fahrenheit = !s.fahrenheit;
                cx.notify()
            }),
        )
        .glass(Glass::regular().rounded(tile * 0.22).tint(rgba(0x287de131)))
        .size(px(tile))
        .child(
            column()
                .size_full()
                .p(px(tile * 0.115))
                .justify_between()
                .child(
                    column()
                        .child(text("Lake Tahoe", 17. * fs).font_weight(FontWeight::SEMIBOLD))
                        .child(
                            text(if far { "68°" } else { "20°" }, 46. * fs)
                                .font_weight(FontWeight::LIGHT),
                        ),
                )
                .child(
                    column()
                        .child(
                            div()
                                .relative()
                                .w(px(39. * fs))
                                .h(px(27. * fs))
                                .child(div().absolute().right_0().top_0().child(glyph(
                                    Light,
                                    22. * fs,
                                    0xffd64e,
                                )))
                                .child(
                                    div().absolute().left_0().bottom(px(-5. * fs)).child(glyph(
                                        Weather,
                                        30. * fs,
                                        WHITE,
                                    )),
                                ),
                        )
                        .child(text("Partly Cloudy", 14. * fs).font_weight(FontWeight::SEMIBOLD))
                        .child(text(
                            if far {
                                "H 74°   L 52°"
                            } else {
                                "H 23°   L 11°"
                            },
                            13. * fs,
                        )),
                ),
        )
    }

    fn controls(&self, width: f32, cx: &Context<Self>) -> impl IntoElement {
        let gap = (width * 0.041).round();
        let tile = (width - gap) / 2.;
        let cell = (tile - gap) / 2.;
        let focus = self.toggles[4];
        let level = |i: usize| {
            let value = self.levels[i];
            let icon = if i == 0 {
                Light
            } else if value < 0.01 {
                SoundOff
            } else {
                Sound
            };
            let fg = if value > 0.19 { INK } else { WHITE };
            GlassSlider::new(
                ("level", i),
                ["Brightness", "Volume"][i],
                value,
                cx.processor(move |s, v, _, cx| {
                    s.levels[i] = v;
                    cx.notify()
                }),
            )
            .vertical(true)
            .w(px(cell))
            .h(px(tile))
            .child(
                row()
                    .absolute()
                    .w_full()
                    .justify_center()
                    .bottom(px(cell * 0.31))
                    .child(glyph(icon, cell * 0.39, fg)),
            )
        };
        column()
            .gap(px(gap))
            .flex_none()
            .w(px(width))
            .child(
                row()
                    .gap(px(gap))
                    .child(
                        column()
                            .gap(px(gap))
                            .child(
                                row()
                                    .gap(px(gap))
                                    .child(self.control(0, cell, cx))
                                    .child(self.control(1, cell, cx)),
                            )
                            .child(
                                row()
                                    .gap(px(gap))
                                    .child(self.control(2, cell, cx))
                                    .child(self.control(3, cell, cx)),
                            ),
                    )
                    .child(self.weather(tile, cx)),
            )
            .child(
                row()
                    .gap(px(gap))
                    .child(
                        column()
                            .gap(px(gap))
                            .child(
                                GlassButton::new(
                                    "focus",
                                    "Focus",
                                    cx.listener(|s, _, _, cx| {
                                        s.toggles[4] = !s.toggles[4];
                                        cx.notify()
                                    }),
                                )
                                .glass(
                                    if focus {
                                        Glass::regular().tint(rgba(0x6959f4cc))
                                    } else {
                                        Glass::regular()
                                    }
                                    .capsule(),
                                )
                                .selected(focus)
                                .w(px(tile))
                                .h(px(cell))
                                .child(
                                    row()
                                        .gap(px(10.))
                                        .child(glyph(Moon, cell * 0.36, WHITE))
                                        .child(
                                            text(
                                                if focus { "Focused" } else { "Focus" },
                                                cell * 0.217,
                                            )
                                            .font_weight(FontWeight::SEMIBOLD),
                                        ),
                                ),
                            )
                            .child(
                                row()
                                    .gap(px(gap))
                                    .child(self.control(5, cell, cx))
                                    .child(self.control(6, cell, cx)),
                            ),
                    )
                    .child(level(0))
                    .child(level(1)),
            )
    }
    fn setting(&self, i: usize, cx: &Context<Self>) -> impl IntoElement {
        let p = self.preferences;
        let name = ["Reduce transparency", "Reduce motion", "Increase contrast"][i];
        let checked = [p.reduce_transparency, p.reduce_motion, p.high_contrast][i];
        row()
            .w_full()
            .justify_between()
            .child(text(name, 15.))
            .child(GlassSwitch::new(
                name,
                name,
                checked,
                cx.processor(move |s, v, _, cx| {
                    match i {
                        0 => s.preferences.reduce_transparency = v,
                        1 => s.preferences.reduce_motion = v,
                        _ => s.preferences.high_contrast = v,
                    }
                    cx.notify()
                }),
            ))
    }
    fn options(&self, width: f32, cx: &Context<Self>) -> impl IntoElement {
        GlassSurface::new("prefs")
            .w(px(width))
            .p(px(22.))
            .flex()
            .flex_col()
            .gap(px(9.))
            .child(heading("Accessibility"))
            .children((0..3).map(|i| self.setting(i, cx)))
            .child(
                GlassButton::new(
                    "done",
                    "Done",
                    cx.listener(|s, _, _, cx| {
                        s.settings = false;
                        cx.notify()
                    }),
                )
                .mt(px(7.))
                .glass(Glass::regular().capsule().tint(rgba(0x087cfde5))),
            )
    }
    fn parameter(&self, i: usize, cx: &Context<Self>) -> impl IntoElement {
        let title = ["Refraction", "Frost", "Light angle", "Separation"][i];
        let value = [
            self.bend,
            self.frost,
            self.light,
            if self.merged { 0. } else { self.spacing },
        ][i];
        let value_text = if i == 2 {
            format!("{:.0}°", value * 360.)
        } else {
            format!("{:.0}%", value * 100.)
        };
        column()
            .gap(px(5.))
            .w_full()
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(text(title, 14.).font_weight(FontWeight::SEMIBOLD))
                    .child(text(value_text, 14.)),
            )
            .child(
                GlassSlider::new(
                    title,
                    title,
                    value,
                    cx.processor(move |s, v, _, cx| {
                        match i {
                            0 => s.bend = v,
                            1 => s.frost = v,
                            2 => s.light = v,
                            _ => {
                                s.spacing = v;
                                s.merged = false;
                            }
                        }
                        cx.notify()
                    }),
                )
                .h(px(28.))
                .glass(Glass::regular().capsule().tint(rgba(0x19293f52))),
            )
    }
    fn materials(&self, width: f32, side_by_side: bool, cx: &Context<Self>) -> impl IntoElement {
        let g = match self.variant {
            0 => Glass::regular(),
            1 => Glass::clear(),
            _ => Glass::clear().tint(rgba(0xd351f38f)),
        }
        .refraction((self.bend * 3.6) as f32)
        .blur((self.frost * 28.) as f32);
        let sample = column()
            .w(px(width))
            .gap(px(15.))
            .items_center()
            .child(
                GlassSurface::new("sample")
                    .interactive(true)
                    .glass(g.capsule())
                    .size(px(105.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph(Spark, 48., WHITE)),
            )
            .child(
                GlassTabs::new(
                    "variants",
                    ["Regular", "Clear", "Tinted"],
                    self.variant,
                    cx.processor(|s, i, _, cx| {
                        s.variant = i;
                        s.frost = if i == 0 { 0.62 } else { 0.05 };
                        cx.notify()
                    }),
                )
                .label("Material")
                .text_size(px(14.)),
            );
        preview(side_by_side).child(sample).child(
            GlassSurface::new("parameters")
                .w(px(width))
                .p(px(20.))
                .gap(px(12.))
                .flex()
                .flex_col()
                .children((0..3).map(|i| self.parameter(i, cx))),
        )
    }
    fn motion(
        &self,
        width: f32,
        side_by_side: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let r = width * 0.176;
        let center = width * 0.5;
        let distance = if self.merged {
            0.
        } else {
            (self.spacing as f32 * (center - r - 8.)).max(0.)
        };
        let root = cx.entity();
        let drag = ui::drag_region(
            "lens-drag",
            w,
            cx,
            |_, _| Some(maui::DragConstraint::Axis(maui::Axis::Horizontal)),
            move |e, b, _, cx| {
                root.update(cx, |s, cx| {
                    s.dragging_lens =
                        matches!(e.phase, maui::TouchPhase::Started | maui::TouchPhase::Moved);
                    if e.phase != maui::TouchPhase::Cancelled {
                        let dx = f32::from(e.position.x - b.origin.x) - center;
                        s.spacing = (dx.abs() / (center - r - 8.).max(1.)).min(1.) as f64;
                        s.merged = false;
                    }
                    cx.notify()
                })
            },
        );
        let glass = Glass::clear()
            .refraction(2.3)
            .shine(1.45)
            .magnification(1.16);
        preview(side_by_side)
            .child(
                div()
                    .relative()
                    .w(px(width))
                    .h(px(r * 2. + 30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        text("Liquid", width * 0.185)
                            .text_color(rgb(0x0a2157))
                            .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        div().absolute().size_full().top_0().left_0().child(
                            GlassContainer::new("merge")
                                .glass(glass)
                                .animated(!self.dragging_lens)
                                .size_full()
                                .spacing(48.)
                                .shape(GlassShape::circle("left", center - distance, r + 15., r))
                                .shape(GlassShape::circle("right", center + distance, r + 15., r))
                                .child(drag),
                        ),
                    ),
            )
            .child(
                GlassSurface::new("motion-options")
                    .w(px(width))
                    .p(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        row()
                            .justify_between()
                            .child(heading("Fusion"))
                            .child(glyph(Arrow, 24., WHITE)),
                    )
                    .child(self.parameter(3, cx))
                    .child(
                        GlassButton::new(
                            "fuse",
                            if self.merged { "Separate" } else { "Merge" },
                            cx.listener(|s, _, _, cx| {
                                if s.merged && s.spacing < 0.1 {
                                    s.spacing = 0.85;
                                }
                                s.merged = !s.merged;
                                cx.notify()
                            }),
                        )
                        .glass(Glass::regular().capsule().tint(rgba(0x087cfdeb))),
                    ),
            )
    }
}

impl Render for AppView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = w.fully_visible_bounds();
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let pad = (width * 0.042).clamp(12., 26.);
        let inset = (height * 0.032).clamp(8., pad);
        let available = (width - 2. * pad).max(0.);
        let panel = available.min((height - 206.).clamp(268., 392.));
        let side_by_side = available >= 2. * 344. + PREVIEW_GAP
            || (height < 620. && available >= 2. * 268. + PREVIEW_GAP);
        let preview_width = if side_by_side {
            ((available - PREVIEW_GAP) / 2.).min(344.)
        } else {
            panel
        };
        let nav_w = available.min(410.);
        let mut prefs = self.preferences;
        let angle = (self.light as f32) * std::f32::consts::TAU;
        prefs.light = [-angle.sin(), -angle.cos()];
        let current = if self.settings { 4 } else { self.page };
        let content = match current {
            0 => self.controls(panel, cx).into_any_element(),
            1 => self
                .materials(preview_width, side_by_side, cx)
                .into_any_element(),
            2 => self
                .motion(preview_width, side_by_side, w, cx)
                .into_any_element(),
            3 => self.catalog.view(cx),
            _ => self.options(panel, cx).into_any_element(),
        };
        let motion = (!prefs.reduce_motion).then_some(prefs.spring);
        let t = ui::spring_value_from(("reveal", current), 0., 1., motion, w, cx).clamp(0., 1.);
        let body = div()
            .id(("body", current))
            .flex_1()
            .w_full()
            .min_h_0()
            .opacity(0.4 + 0.6 * t);
        let body = if current == 3 {
            // Keep navigation and detail on one baseline, independent of the
            // selected example's height. Preserve space on short windows.
            let top = ((height - 480.) * 0.105).clamp(0., 48.);
            body.flex().justify_center().pt(px(top)).child(content)
        } else {
            body.overflow_y_scroll().child(
                column()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .min_h(maui::relative(1.))
                    .py(px(10.))
                    .child(ui::translate(div().flex_none().child(content), move |_| {
                        maui::point(px(0.), px((1. - t) * 10.))
                    })),
            )
        };
        GlassScene::new()
            .settings(prefs)
            .child(
                img(self.wallpaper.clone())
                    .object_fit(maui::ObjectFit::Cover)
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .child(div().absolute().top_0().left_0().w_full().h(px(128.)).bg(
                maui::linear_gradient(
                    180.,
                    maui::linear_color_stop(rgba(0x07183778), 0.),
                    maui::linear_color_stop(rgba(0x07183700), 1.),
                ),
            ))
            .child(
                column()
                    .absolute()
                    .left(bounds.left())
                    .top(bounds.top())
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .text_color(rgb(WHITE))
                    .items_center()
                    .py(px(inset))
                    .px(px(pad))
                    .gap(px(if height < 480. { 4. } else { 8. }))
                    .child(self.header(cx))
                    .child(body)
                    .child(
                        GlassTabs::new(
                            "pages",
                            ["Controls", "Materials", "Motion", "Library"],
                            self.page,
                            cx.processor(|s, i, _, cx| {
                                s.page = i;
                                s.settings = false;
                                cx.notify()
                            }),
                        )
                        .label("Gallery")
                        .icons([Controls, Layers, Motion, Spark].map(|i| glyph(i, 22., WHITE)))
                        .text_size(px(if width < 360. { 10. } else { 12. }))
                        .w(px(nav_w))
                        .h(px(66.)),
                    ),
            )
    }
}

#[cfg(all(
    test,
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod tests;
