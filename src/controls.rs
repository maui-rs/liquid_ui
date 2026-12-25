use crate::{Glass, GlassSettings, GlassTheme, focus, motion, scene::Layer};
use maui::{
    AnyElement, App, ClickEvent, ElementId, Role, SharedString, StyleRefinement, Toggled, Window,
    div,
    prelude::*,
    px, relative, rgb, rgba,
    ui::{self, ChoiceGroup, Selection, ValueRange},
};

type Action = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Change<T> = Box<dyn Fn(T, &mut Window, &mut App)>;
type DragHandler = Box<dyn Fn(&mut Window, &mut App)>;

fn toggled(on: bool) -> Toggled {
    if on { Toggled::True } else { Toggled::False }
}

fn button_layer(
    id: &ElementId,
    glass: Glass,
    disabled: bool,
    w: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = w.control_state(id.clone());
    let mut layer = Layer::new(id.clone(), glass);
    layer.interactive = !disabled;
    layer.pressure = motion::state((id.clone(), "press"), state.pressed && !disabled, w, cx);
    layer.element(w, cx)
}

/// The visual emphasis of a button, independent of its label or icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassButtonStyle {
    #[default]
    Standard,
    Prominent,
    Destructive,
    Plain,
}

/// A capsule button. Add custom content to replace the visible label while
/// keeping the accessible name. Set equal width and height for an icon button.
#[derive(maui::IntoElement)]
pub struct GlassButton {
    id: ElementId,
    label: SharedString,
    action: Action,
    glass: Glass,
    disabled: bool,
    selected: Option<bool>,
    emphasis: GlassButtonStyle,
    help: Option<SharedString>,
    style: StyleRefinement,
    content: Vec<AnyElement>,
}
impl GlassButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            action: Box::new(action),
            glass: Glass::regular().capsule(),
            disabled: false,
            selected: None,
            emphasis: GlassButtonStyle::Standard,
            help: None,
            style: Default::default(),
            content: Vec::new(),
        }
    }
    pub fn glass(mut self, value: Glass) -> Self {
        self.glass = value;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = Some(on);
        self
    }
    pub fn button_style(mut self, style: GlassButtonStyle) -> Self {
        self.emphasis = style;
        self
    }
    pub fn prominent(self) -> Self {
        self.button_style(GlassButtonStyle::Prominent)
    }
    /// Describe an icon or shortcut to both pointer and screen reader users.
    pub fn help(mut self, text: impl Into<SharedString>) -> Self {
        self.help = Some(text.into());
        self
    }
    pub fn destructive(self) -> Self {
        self.button_style(GlassButtonStyle::Destructive)
    }
}
impl Styled for GlassButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl ParentElement for GlassButton {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(children)
    }
}
impl RenderOnce for GlassButton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let mut glass = match self.emphasis {
            GlassButtonStyle::Standard
                if self.selected == Some(true) && self.glass.tint.a == 0. =>
            {
                self.glass.tint(t.accent)
            }
            GlassButtonStyle::Standard => self.glass,
            GlassButtonStyle::Prominent => self.glass.tint(t.accent),
            GlassButtonStyle::Destructive => self.glass.tint(t.destructive),
            GlassButtonStyle::Plain => Glass::identity(),
        };
        glass.tint = motion::tint(self.id.clone(), glass.tint, w, cx);
        let layer = button_layer(&self.id, glass, self.disabled, w, cx);
        let mut button = ui::pressable(
            self.id,
            Role::Button,
            self.label.clone(),
            self.disabled,
            self.action,
        )
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .h(px(46.))
        .flex_none()
        .rounded(px(self.glass.radius.min(1000.)))
        .text_color(t.foreground)
        .when(
            self.emphasis == GlassButtonStyle::Plain && !self.disabled,
            |el| el.hover(|s| s.bg(t.selected)).active(|s| s.bg(t.separator)),
        )
        .when(self.content.is_empty(), |el| el.px(px(20.)))
        .when_some(self.selected, |el, v| el.aria_toggled(toggled(v)))
        .when_some(self.help, |el, text| {
            el.aria_description(text.clone())
                .tooltip(move |_, cx| cx.new(|_| GlassTooltip(text.clone())).into())
        })
        .when(self.disabled, |el| el.opacity(0.45))
        .when(!self.disabled, |el| {
            el.focus_visible(focus)
                .on_mouse_move(|_, w, _| w.refresh())
                .on_hover(|_, w, _| w.refresh())
        })
        .child(layer);
        button.style().refine(&self.style);
        if self.content.is_empty() {
            button.child(self.label)
        } else {
            button.children(self.content)
        }
    }
}

struct GlassTooltip(SharedString);
impl Render for GlassTooltip {
    fn render(&mut self, _: &mut Window, _: &mut maui::Context<Self>) -> impl IntoElement {
        crate::GlassSurface::new("help")
            .glass(Glass::regular().rounded(14.).tint(rgba(0x102036c8)))
            .max_w(px(300.))
            .px(px(12.))
            .py(px(8.))
            .text_size(px(13.))
            .text_color(rgb(0xffffff))
            .child(self.0.clone())
    }
}

/// A controlled switch with an interruptible spring. The hit target is larger
/// than the visible track.
#[derive(maui::IntoElement)]
pub struct GlassSwitch {
    id: ElementId,
    label: SharedString,
    value: bool,
    change: Change<bool>,
    disabled: bool,
    glass: Glass,
}
impl GlassSwitch {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            change: Box::new(change),
            disabled: false,
            glass: Glass::regular().tint(rgba(0x21d766ef)).capsule(),
        }
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub fn glass(mut self, value: Glass) -> Self {
        self.glass = value;
        self
    }
}
impl RenderOnce for GlassSwitch {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let settings = GlassSettings::current(w, cx);
        let on = ui::spring_value(
            (self.id.clone(), "toggle"),
            u8::from(self.value) as f32,
            settings.motion(),
            w,
            cx,
        )
        .clamp(0., 1.);
        let x = if w.system_preferences().right_to_left {
            1. - on
        } else {
            on
        };
        let pressed = w.control_state(self.id.clone()).pressed && !self.disabled;
        let stretch = motion::state((self.id.clone(), "thumb"), pressed, w, cx) * 6.;
        let mut glass = self.glass;
        glass.tint.a *= on;
        let track = button_layer(&self.id, glass, self.disabled, w, cx);
        ui::toggle(
            self.id,
            Role::Switch,
            self.label,
            toggled(self.value),
            self.disabled,
            self.change,
        )
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .w(px(62.))
        .h(px(44.))
        .rounded_full()
        .focus_visible(focus)
        .when(!self.disabled, |el| {
            el.on_mouse_move(|_, w, _| w.refresh())
                .on_hover(|_, w, _| w.refresh())
        })
        .when(self.disabled, |el| el.opacity(0.45))
        .child(
            div().relative().w(px(56.)).h(px(33.)).child(track).child(
                div()
                    .absolute()
                    .left(px(3. + (23. - stretch) * x))
                    .top(px(3.))
                    .h(px(27.))
                    .w(px(27. + stretch))
                    .rounded_full()
                    .bg(rgb(0xffffff))
                    .shadow_sm(),
            ),
        )
    }
}

/// A glass level control. By default the value is a fraction from zero to one.
/// Use [Self::range] for an application-specific scale.
#[derive(maui::IntoElement)]
pub struct GlassSlider {
    id: ElementId,
    label: SharedString,
    value: f64,
    change: Change<f64>,
    min: f64,
    max: f64,
    step: f64,
    disabled: bool,
    vertical: bool,
    value_format: Option<Box<dyn Fn(f64) -> SharedString>>,
    begin: Option<DragHandler>,
    release: Option<DragHandler>,
    glass: Glass,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}
impl GlassSlider {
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
            change: Box::new(change),
            min: 0.,
            max: 1.,
            step: 0.,
            disabled: false,
            vertical: false,
            value_format: None,
            begin: None,
            release: None,
            glass: Glass::regular().capsule(),
            style: Default::default(),
            children: vec![],
        }
    }
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }
    pub fn vertical(mut self, value: bool) -> Self {
        self.vertical = value;
        self
    }
    pub fn value_format(mut self, format: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.value_format = Some(Box::new(format));
        self
    }
    pub fn on_drag_start(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.begin = Some(Box::new(action));
        self
    }
    pub fn on_release(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.release = Some(Box::new(action));
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub fn glass(mut self, value: Glass) -> Self {
        self.glass = value;
        self
    }
}
impl Styled for GlassSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl ParentElement for GlassSlider {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(children)
    }
}
impl RenderOnce for GlassSlider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = w.system_preferences().right_to_left;
        let vertical = self.vertical;
        let range = ValueRange::new(self.min, self.max);
        let range = if self.step > 0. {
            range.step(self.step)
        } else {
            range
        };
        let settings = GlassSettings::current(w, cx);
        let mut layer = Layer::new(self.id.clone(), self.glass);
        layer.interactive = !self.disabled;
        let mut control = ui::RangeControl::new(
            self.id,
            self.label,
            range,
            self.value,
            move |v, _, w, cx| (self.change)(v, w, cx),
        )
        .axis(if vertical {
            maui::Axis::Vertical
        } else {
            maui::Axis::Horizontal
        })
        .disabled(self.disabled)
        .motion(settings.motion());
        if let Some(f) = self.value_format {
            control = control.value_format(f);
        }
        if let Some(f) = self.begin {
            control = control.on_drag_start(f);
        }
        if let Some(f) = self.release {
            control = control.on_release(f);
        }
        let mut root = control
            .render_with(
                w,
                cx,
                move |fraction, _| {
                    layer.fill = Some((fraction, vertical, rtl));
                    SliderFace(layer, self.children).into_any_element()
                },
                |thumb| {
                    thumb
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded_full()
                        .focus_visible(focus)
                },
            )
            .flex_none()
            .when(vertical, |el| el.w(px(72.)).h(px(160.)))
            .when(!vertical, |el| el.w_full().h(px(44.)))
            .when(self.disabled, |el| el.opacity(0.45))
            .when(!self.disabled, |el| {
                el.on_mouse_move(|_, w, _| w.refresh())
                    .on_hover(|_, w, _| w.refresh())
            });
        root.style().refine(&self.style);
        root
    }
}
#[derive(maui::IntoElement)]
struct SliderFace(Layer, Vec<AnyElement>);
impl RenderOnce for SliderFace {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.0.element(w, cx))
            .children(self.1)
    }
}

/// Single selection with an animated capsule and roving keyboard focus.
#[derive(maui::IntoElement)]
pub struct GlassTabs {
    choices: ChoiceGroup,
    label: SharedString,
    count: usize,
    selected: usize,
    style: StyleRefinement,
    glass: Glass,
    icons: Vec<AnyElement>,
    disabled: std::collections::BTreeSet<usize>,
    segmented: bool,
}
impl GlassTabs {
    pub fn new(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let labels: Vec<SharedString> = labels.into_iter().map(Into::into).collect();
        let count = labels.len();
        let selected = selected.min(count.saturating_sub(1));
        let choices = ChoiceGroup::new(
            id,
            labels,
            Selection::Single((count > 0).then_some(selected)),
            move |s, w, cx| {
                if let Selection::Single(Some(i)) = s {
                    change(i, w, cx)
                }
            },
        );
        Self {
            choices,
            count,
            selected,
            label: "Sections".into(),
            style: Default::default(),
            glass: Glass::regular().capsule(),
            icons: vec![],
            disabled: Default::default(),
            segmented: false,
        }
    }
    pub fn glass(mut self, value: Glass) -> Self {
        self.glass = value;
        self
    }
    pub fn label(mut self, value: impl Into<SharedString>) -> Self {
        self.label = value.into();
        self
    }
    pub fn icons(mut self, icons: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.icons = icons.into_iter().map(|e| e.into_any_element()).collect();
        self
    }
    pub fn disabled(mut self, items: impl IntoIterator<Item = usize>) -> Self {
        self.disabled.extend(items);
        self.choices = self.choices.disabled(self.disabled.iter().copied());
        self
    }
    /// Use radio semantics for a segmented picker.
    pub fn segmented(mut self) -> Self {
        self.segmented = true;
        self
    }
}
impl Styled for GlassTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassTabs {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.choices.id().clone();
        let t = GlassTheme::current(w);
        let disabled = self.disabled;
        let segmented = self.segmented;
        let n = self.count.max(1) as f32;
        let slide = motion::Indicator::sample(id.clone(), self.selected, self.count, w, cx);
        let x = if w.system_preferences().right_to_left {
            n - 1. - slide.position
        } else {
            slide.position
        };
        let bg = Layer::new(id.clone(), self.glass).element(w, cx);
        let row = div()
            .relative()
            .h(px(54.))
            .w_full()
            .flex_none()
            .p(px(5.))
            .child(bg)
            .when(self.count > 0, |el| {
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .p(px(5.))
                        .child(
                            div().relative().size_full().child(
                                div()
                                    .absolute()
                                    .h_full()
                                    .left(relative((x - slide.stretch) / n))
                                    .w(relative((1. + 2. * slide.stretch) / n))
                                    .rounded_full()
                                    .bg(t.selected)
                                    .border_1()
                                    .border_color(rgba(0xffffff42)),
                            ),
                        ),
                )
            });
        let mut icons = self.icons.into_iter();
        let mut root = self
            .choices
            .render_items_in(
                row,
                if segmented {
                    Role::RadioButton
                } else {
                    Role::Tab
                },
                w,
                cx,
                move |index, label, selected, el, w, cx| {
                    let emphasis = w.with_id(id.clone(), |w| {
                        motion::state(("emphasis", index), selected, w, cx)
                    });
                    let icon = icons.next();
                    el.h_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .flex_1()
                        .min_w_0()
                        .gap(px(2.))
                        .rounded_full()
                        .focus_visible(focus)
                        .when(!disabled.contains(&index), |el| {
                            el.hover(|s| s.bg(rgba(0xffffff14)))
                                .active(|s| s.bg(t.separator))
                        })
                        .when(disabled.contains(&index), |el| el.opacity(0.42))
                        .text_color(motion::mix(t.secondary, t.foreground, emphasis))
                        .font_weight(maui::FontWeight::MEDIUM)
                        .children(icon)
                        .child(div().min_w_0().max_w_full().truncate().child(label.clone()))
                },
            )
            .role(if segmented {
                Role::RadioGroup
            } else {
                Role::TabList
            })
            .aria_label(self.label);
        root.style().refine(&self.style);
        root
    }
}
