//! Editor-backed fields and value controls.
use crate::{Glass, GlassSettings, GlassSurface, GlassTheme, column, focus, motion, row};
use maui::{
    AnyElement, App, ElementId, FocusHandle, Role, SharedString, StyleRefinement, TextInputAction,
    TextInputConfiguration, TextInputPurpose, Toggled, Window, div, prelude::*, px, relative, rgba,
    ui,
};
use std::rc::Rc;

type Change<T> = Box<dyn Fn(T, &mut Window, &mut App)>;
type StepChange = Rc<dyn Fn(f64, &mut Window, &mut App)>;

/// A controlled MAUI editor with an accessible name independent of its placeholder.
/// Search, password and multiline variants all keep the native editing pipeline.
#[derive(maui::IntoElement)]
pub struct GlassTextField {
    id: ElementId,
    editor: ui::TextField,
    configuration: TextInputConfiguration,
    label: SharedString,
    focus: Option<FocusHandle>,
    controller: ui::TextController,
    disabled: bool,
    read_only: bool,
    error: Option<SharedString>,
    rows: usize,
    clearable: bool,
    empty: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    glass: Glass,
    style: StyleRefinement,
}
impl GlassTextField {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<String>,
        change: impl Fn(String, &mut App) + 'static,
    ) -> Self {
        let id = id.into();
        let label = label.into();
        let value = value.into();
        let empty = value.is_empty();
        let editor = ui::TextField::new((id.clone(), "input"), value, change)
            .label(label.clone())
            .placeholder(label.to_string());
        Self {
            id,
            editor,
            configuration: Default::default(),
            label,
            focus: None,
            controller: Default::default(),
            disabled: false,
            read_only: false,
            error: None,
            rows: 1,
            clearable: false,
            empty,
            leading: None,
            trailing: None,
            glass: Glass::regular().rounded(18.),
            style: Default::default(),
        }
    }
    pub fn search(mut self) -> Self {
        self.configuration.input_action = TextInputAction::Search;
        self.clearable = true;
        self.glass = self.glass.capsule();
        self.leading(maui::svg().data(br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round"><circle cx="10" cy="10" r="7"/><path d="M15 15l6 6"/></svg>"#).size(px(19.)).text_color(maui::rgb(0xffffff)).flex_none())
    }
    pub fn secure(mut self) -> Self {
        self.configuration.purpose = TextInputPurpose::Password;
        self.configuration.autocorrect = false;
        self.configuration.suggestions = false;
        self.configuration.autofill = Some("current-password");
        self
    }
    pub fn multiline(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self.configuration.multiline = true;
        self
    }
    pub fn configuration(mut self, v: TextInputConfiguration) -> Self {
        self.configuration = v;
        self
    }
    pub fn placeholder(mut self, v: impl Into<String>) -> Self {
        self.editor = self.editor.placeholder(v);
        self
    }
    pub fn controller(mut self, v: &ui::TextController) -> Self {
        self.controller = v.clone();
        self
    }
    pub fn track_focus(mut self, v: &FocusHandle) -> Self {
        self.focus = Some(v.clone());
        self
    }
    pub fn max_length(mut self, v: usize) -> Self {
        self.editor = self.editor.max_length(v);
        self
    }
    pub fn on_submit(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.editor = self.editor.on_submit(f);
        self
    }
    pub fn edit_filter(
        mut self,
        f: impl Fn(&ui::TextEditingValue, ui::TextEditingValue) -> ui::TextEditingValue + 'static,
    ) -> Self {
        self.editor = self.editor.edit_filter(f);
        self
    }
    pub fn error(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn read_only(mut self, v: bool) -> Self {
        self.read_only = v;
        self
    }
    pub fn clearable(mut self, v: bool) -> Self {
        self.clearable = v;
        self
    }
    pub fn leading(mut self, v: impl IntoElement) -> Self {
        self.leading = Some(v.into_any_element());
        self
    }
    pub fn trailing(mut self, v: impl IntoElement) -> Self {
        self.trailing = Some(v.into_any_element());
        self
    }
    pub fn glass(mut self, v: Glass) -> Self {
        self.glass = v;
        self
    }
}
impl Styled for GlassTextField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassTextField {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let handle = self.focus.unwrap_or_else(|| {
            w.use_keyed_state((self.id.clone(), "editor-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone()
        });
        let scale = w.system_preferences().text_scale.clamp(1., 3.);
        if self.configuration.purpose == TextInputPurpose::Password {
            self.configuration.multiline = false;
            self.configuration.suggestions = false;
            self.configuration.autocorrect = false;
        }
        let rows = if self.configuration.multiline {
            self.rows
        } else {
            1
        };
        let mut editor = self
            .editor
            .configuration(self.configuration)
            .controller(&self.controller)
            .track_focus(&handle)
            .read_only(self.read_only)
            .disabled(self.disabled)
            .invalid(self.error.is_some())
            .style(ui::TextFieldStyle {
                accent: t.foreground.into(),
                selection: rgba(0x549bff99).into(),
                placeholder: t.secondary.into(),
            });
        if let Some(message) = self.error.as_ref() {
            editor = editor.description(message.clone());
        }
        let focused = handle.is_focused(w) && !self.disabled;
        let outline = motion::tint(
            self.id.clone(),
            if self.error.is_some() {
                t.destructive
            } else if focused {
                t.foreground
            } else {
                rgba(0)
            },
            w,
            cx,
        );
        let clearable = self.clearable && !self.disabled && !self.read_only;
        let clear = motion::state(
            (self.id.clone(), "clear-button"),
            clearable && !self.empty,
            w,
            cx,
        );
        let mut surface = GlassSurface::new(self.id)
            .glass(self.glass)
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(14.))
            .py(px(9.))
            .min_h(px(46.))
            .text_color(t.foreground)
            .rounded(px(self.glass.radius.min(1000.)))
            .border_2()
            .border_color(outline)
            .children(self.leading)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .h(px(23. * scale * rows as f32))
                    .text_size(px(16. * scale))
                    .line_height(px(23. * scale))
                    .child(editor),
            );
        if clearable {
            let controller = self.controller;
            let button = ui::pressable(
                "clear",
                Role::Button,
                format!("Clear {}", self.label),
                self.empty,
                move |_, w, cx| {
                    controller.clear(w, cx);
                    handle.focus(w, cx);
                },
            )
            .flex()
            .items_center()
            .justify_center()
            .w(px(30.))
            .h(px(23. * scale))
            .flex_none()
            .opacity(clear)
            .rounded_full()
            .focus_visible(focus)
            .child(
                crate::row()
                    .justify_center()
                    .size(px(21.))
                    .rounded_full()
                    .bg(t.selected)
                    .child("×"),
            );
            surface = if self.empty {
                surface.child(ui::inert(button))
            } else {
                surface.child(button)
            };
        }
        let mut root = column()
            .flex_none()
            .min_w_0()
            .w_full()
            .gap(px(4.))
            .when(self.disabled, |el| el.opacity(0.48))
            .child(surface.children(self.trailing))
            .when_some(self.error, |el, msg| {
                el.child(
                    div()
                        .id("error")
                        .role(Role::Alert)
                        .text_color(t.foreground)
                        .text_size(px(13.))
                        .child(msg),
                )
            });
        root.style().refine(&self.style);
        root
    }
}

/// A labeled two- or three-state checkbox. Activation of a mixed value selects it.
#[derive(maui::IntoElement)]
pub struct GlassCheckbox {
    id: ElementId,
    label: SharedString,
    value: Toggled,
    disabled: bool,
    change: Change<bool>,
}
impl GlassCheckbox {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: if value { Toggled::True } else { Toggled::False },
            change: Box::new(change),
            disabled: false,
        }
    }
    pub fn mixed(mut self) -> Self {
        self.value = Toggled::Mixed;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for GlassCheckbox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let active = self.value != Toggled::False;
        let fraction = ui::spring_value(
            (self.id.clone(), "check"),
            if active { 1. } else { 0. },
            GlassSettings::current(w, cx).motion(),
            w,
            cx,
        )
        .clamp(0., 1.);
        let mut color = t.accent;
        color.a *= fraction;
        ui::toggle(
            self.id,
            Role::CheckBox,
            self.label.clone(),
            self.value,
            self.disabled,
            self.change,
        )
        .min_h(px(44.))
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(10.))
        .px(px(4.))
        .text_color(t.foreground)
        .when(!self.disabled, |el| {
            el.focus_visible(focus).hover(|s| s.bg(t.separator))
        })
        .when(self.disabled, |el| el.opacity(0.44))
        .child(
            GlassSurface::new("mark")
                .glass(Glass::regular().rounded(7.).tint(color))
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.))
                .flex_none()
                .child(
                    div()
                        .opacity(fraction)
                        .font_weight(maui::FontWeight::BOLD)
                        .child(if self.value == Toggled::Mixed {
                            "−"
                        } else {
                            "✓"
                        }),
                ),
        )
        .child(self.label)
    }
}

/// An increment/decrement control. Values are clamped and snapped like slider input.
#[derive(maui::IntoElement)]
pub struct GlassStepper {
    id: ElementId,
    label: SharedString,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    disabled: bool,
    change: StepChange,
    format: Option<Box<dyn Fn(f64) -> SharedString>>,
}
impl GlassStepper {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f64,
        change: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            min: 0.,
            max: 100.,
            step: 1.,
            disabled: false,
            change: Rc::new(change),
            format: None,
        }
    }
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    pub fn step(mut self, v: f64) -> Self {
        self.step = v;
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn value_format(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.format = Some(Box::new(f));
        self
    }
}
impl RenderOnce for GlassStepper {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let range = ui::ValueRange::new(self.min, self.max).step(self.step);
        let v = range.normalize(self.value);
        let f = motion::replacement((self.id.clone(), "number"), v, w, cx);
        let label = self
            .format
            .map_or_else(|| step_label(v, self.min, self.max, self.step), |f| f(v));
        let action = |delta: i32, name: &'static str, icon: &'static str| {
            let next = range.step_by(v, delta);
            let disabled = self.disabled || v == next;
            let change = self.change.clone();
            ui::pressable(
                name,
                Role::Button,
                format!("{name} {}", self.label),
                disabled,
                move |_, w, cx| change(next, w, cx),
            )
            .flex()
            .items_center()
            .justify_center()
            .size(px(44.))
            .rounded_full()
            .text_size(px(23.))
            .when(disabled, |el| el.opacity(0.38))
            .when(!disabled, |el| {
                el.focus_visible(focus)
                    .hover(|s| s.bg(t.selected))
                    .active(|s| s.bg(t.separator))
            })
            .child(icon)
        };
        row()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_value(label.clone())
            .aria_disabled(self.disabled)
            .text_color(t.foreground)
            .gap(px(10.))
            .child(div().min_w_0().flex_1().child(self.label.clone()))
            .child(
                GlassSurface::new("stepper")
                    .glass(Glass::regular().capsule())
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(action(-1, "Decrease", "−"))
                    .child(ui::translate(
                        row()
                            .min_w(px(40.))
                            .justify_center()
                            .opacity(0.45 + f * 0.55)
                            .child(label),
                        move |_| maui::point(px(0.), px((1. - f) * 5.)),
                    ))
                    .child(action(1, "Increase", "+")),
            )
    }
}

// Decimal steps such as 0.1 should display 0.3 at the third stop. Keep the
// actual endpoints intact when the final interval is shorter than one step.
fn step_label(value: f64, min: f64, max: f64, step: f64) -> SharedString {
    if value == min || value == max || value.fract() == 0. {
        return value.to_string().into();
    }
    let digits = |v: f64| {
        v.to_string()
            .split_once('.')
            .map_or(0, |(_, fraction)| fraction.len())
    };
    let decimals = digits(step).max(digits(min));
    let formatted = format!("{value:.decimals$}");
    let text = if decimals > 0 {
        formatted.trim_end_matches('0').trim_end_matches('.')
    } else {
        &formatted
    };
    if text == "-0" {
        "0".into()
    } else {
        text.to_owned().into()
    }
}

#[test]
fn decimal_stepper_labels_hide_rounding_noise() {
    assert_eq!(step_label(0.1 * 3., 0., 1., 0.1).as_ref(), "0.3");
    assert_eq!(step_label(0.15 + 0.2, 0.15, 1., 0.2).as_ref(), "0.35");
    assert_eq!(step_label(1.04, 0., 1.04, 0.1).as_ref(), "1.04");
}

/// A two-thumb slider. Each endpoint is focusable and cannot pass the other.
#[derive(maui::IntoElement)]
pub struct GlassRangeSlider {
    control: ui::RangeControl,
    style: StyleRefinement,
}
impl GlassRangeSlider {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        range: ui::ValueRange,
        values: [f64; 2],
        change: impl Fn([f64; 2], &mut Window, &mut App) + 'static,
    ) -> Self {
        let [a, b] = values;
        let control = ui::RangeControl::new(id, label, range, a.min(b), move |l, h, w, cx| {
            change([l, h.unwrap_or(l)], w, cx)
        })
        .end(a.max(b));
        Self {
            control,
            style: Default::default(),
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.control = self.control.disabled(disabled);
        self
    }
    pub fn value_format(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.control = self.control.value_format(f);
        self
    }
}
impl Styled for GlassRangeSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassRangeSlider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let rtl = w.system_preferences().right_to_left;
        let disabled = self.control.is_disabled();
        let mut root = self
            .control
            .motion(GlassSettings::current(w, cx).motion())
            .render_with(
                w,
                cx,
                move |lo, hi| {
                    let hi = hi.unwrap_or(lo);
                    let left = if rtl { 1. - hi } else { lo };
                    GlassSurface::new("rail")
                        .glass(Glass::regular().capsule())
                        .w_full()
                        .h(px(10.))
                        .child(
                            div()
                                .absolute()
                                .left(relative(left))
                                .w(relative(hi - lo))
                                .h_full()
                                .bg(t.accent)
                                .rounded_full(),
                        )
                        .into_any_element()
                },
                |thumb| {
                    thumb
                        .size(px(26.))
                        .ml(px(-13.))
                        .top(px(9.))
                        .rounded_full()
                        .bg(t.foreground)
                        .shadow_sm()
                        .focus_visible(|s| s.border_2().border_color(t.accent))
                },
            )
            .h(px(44.))
            .w_full()
            .flex_none()
            .when(disabled, |el| el.opacity(0.42));
        root.style().refine(&self.style);
        div().px(px(14.)).child(root)
    }
}
