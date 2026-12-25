//! Grouped content, settings rows, disclosure and single or multiple choice.
use crate::{Glass, GlassSettings, GlassSurface, GlassTheme, column, focus, motion, row};
use maui::{
    AnyElement, App, Axis, ElementId, Role, SharedString, StyleRefinement, Window, div, prelude::*,
    px, ui,
};
use std::collections::BTreeSet;

type Action = Box<dyn Fn(&mut Window, &mut App)>;
type Toggle = Box<dyn Fn(bool, &mut Window, &mut App)>;

/// A semantic list with a single glass background and optional separators.
/// Use MAUI's virtualized list for very large collections.
#[derive(maui::IntoElement)]
pub struct GlassList {
    id: ElementId,
    title: SharedString,
    footer: Option<SharedString>,
    content: Vec<AnyElement>,
    separators: bool,
    glass: Glass,
    style: StyleRefinement,
    role: Role,
}
impl GlassList {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            footer: None,
            content: vec![],
            separators: true,
            glass: Glass::regular().rounded(24.),
            style: Default::default(),
            role: Role::List,
        }
    }
    pub fn form(mut self) -> Self {
        self.role = Role::Form;
        self.separators = false;
        self
    }
    pub fn footer(mut self, text: impl Into<SharedString>) -> Self {
        self.footer = Some(text.into());
        self
    }
    pub fn separators(mut self, enabled: bool) -> Self {
        self.separators = enabled;
        self
    }
    pub fn glass(mut self, glass: Glass) -> Self {
        self.glass = glass;
        self
    }
}
impl Styled for GlassList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl ParentElement for GlassList {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(items)
    }
}
impl RenderOnce for GlassList {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let form = self.role == Role::Form;
        let heading = div()
            .id("title")
            .role(Role::Heading)
            .font_weight(maui::FontWeight::SEMIBOLD)
            .child(self.title.clone());
        let mut panel = GlassSurface::new("group")
            .glass(self.glass)
            .w_full()
            .flex()
            .flex_col()
            .p(px(9.))
            .when(form, |el| el.p(px(14.)).gap(px(12.)));
        let mut title = (!self.title.is_empty()).then_some(heading);
        if form && let Some(title) = title.take() {
            panel = panel.child(
                title
                    .px(px(5.))
                    .pt(px(2.))
                    .text_size(px(20.))
                    .line_height(px(26.)),
            );
        }
        for (i, child) in self.content.into_iter().enumerate() {
            if i > 0 && self.separators {
                panel = panel.child(div().mx(px(10.)).h(px(1.)).bg(t.separator));
            }
            panel = panel.child(child);
        }
        let mut root = column()
            .w_full()
            .flex_none()
            .gap(px(7.))
            .text_color(t.foreground);
        root.style().refine(&self.style);
        root.id(self.id)
            .role(self.role)
            .aria_label(self.title.clone())
            .when_some(title, |el, title| el.child(title.px(px(10.))))
            .child(panel)
            .when_some(self.footer, |el, text| {
                el.child(
                    div()
                        .text_size(px(13.))
                        .text_color(t.secondary)
                        .px(px(10.))
                        .child(text),
                )
            })
    }
}

/// A row for lists and settings forms. A row with its own trailing control
/// can leave the row action unset to keep focus and activation independent.
#[derive(maui::IntoElement)]
pub struct GlassRow {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    action: Option<Action>,
    disabled: bool,
}
impl GlassRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: None,
            action: None,
            disabled: false,
        }
    }
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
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
    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Box::new(f));
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for GlassRow {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let element = match self.action {
            Some(f) => ui::pressable(
                self.id,
                Role::Button,
                self.title.clone(),
                self.disabled,
                move |_, w, cx| f(w, cx),
            )
            .when(!self.disabled, |el| {
                el.focus_visible(focus)
                    .hover(|s| s.bg(t.separator))
                    .active(|s| s.bg(t.selected))
            }),
            None => div()
                .id(self.id)
                .role(Role::ListItem)
                .aria_disabled(self.disabled),
        };
        element
            .flex()
            .items_center()
            .min_h(px(48.))
            .rounded(px(15.))
            .px(px(10.))
            .py(px(6.))
            .gap(px(10.))
            .when(self.disabled, |el| el.opacity(0.45))
            .children(self.leading)
            .child(
                column().flex_1().min_w_0().child(self.title).when_some(
                    self.subtitle,
                    |el, note| {
                        el.child(div().text_size(px(13.)).text_color(t.secondary).child(note))
                    },
                ),
            )
            .children(self.trailing)
    }
}

/// A controlled expandable section. The content keeps its natural size during the reveal.
#[derive(maui::IntoElement)]
pub struct GlassDisclosure {
    id: ElementId,
    title: SharedString,
    open: bool,
    disabled: bool,
    change: Toggle,
    content: Vec<AnyElement>,
}
impl GlassDisclosure {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            open,
            disabled: false,
            change: Box::new(change),
            content: vec![],
        }
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
}
impl ParentElement for GlassDisclosure {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(items)
    }
}
impl RenderOnce for GlassDisclosure {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let f = ui::spring_value(
            (self.id.clone(), "expand"),
            if self.open { 1. } else { 0. },
            GlassSettings::current(w, cx).motion(),
            w,
            cx,
        )
        .clamp(0., 1.);
        let rotation = if w.system_preferences().right_to_left {
            2. - f
        } else {
            f
        };
        let trigger = ui::pressable(
            "expand",
            Role::Button,
            self.title.clone(),
            self.disabled,
            move |_, w, cx| (self.change)(!self.open, w, cx),
        )
        .aria_expanded(self.open)
        .flex()
        .items_center()
        .justify_between()
        .min_h(px(46.))
        .px(px(10.))
        .rounded(px(14.))
        .when(!self.disabled, |el| {
            el.focus_visible(focus).hover(|s| s.bg(t.separator))
        })
        .when(self.disabled, |el| el.opacity(0.45))
        .child(div().flex_1().min_w_0().child(self.title))
        .child(motion::chevron(
            rotation * std::f32::consts::FRAC_PI_2,
            t.secondary,
        ));
        let mut group = column()
            .w_full()
            .flex_none()
            .id(self.id.clone())
            .child(trigger);
        if f > 0. {
            let content = column()
                .px(px(10.))
                .pb(px(8.))
                .gap(px(6.))
                .opacity(f)
                .children(self.content);
            let content = if self.open {
                content.into_any_element()
            } else {
                ui::inert(content).into_any_element()
            };
            group = group.child(ui::reveal(self.id, Axis::Vertical, f, content, w, cx));
        }
        group
    }
}

/// A radio list or checkbox list with a single Tab stop and directional navigation.
#[derive(maui::IntoElement)]
pub struct GlassChoiceList {
    choices: ui::ChoiceGroup,
    label: SharedString,
    disabled: BTreeSet<usize>,
    multiple: bool,
}
impl GlassChoiceList {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selection: ui::Selection,
        change: impl Fn(ui::Selection, &mut Window, &mut App) + 'static,
    ) -> Self {
        let multiple = matches!(selection, ui::Selection::Multiple(_));
        Self {
            choices: ui::ChoiceGroup::new(id, items, selection, change),
            label: label.into(),
            disabled: Default::default(),
            multiple,
        }
    }
    pub fn disabled(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.disabled.extend(indices);
        self.choices = self.choices.disabled(self.disabled.iter().copied());
        self
    }
    pub fn minimum_selected(mut self, n: usize) -> Self {
        self.choices = self.choices.minimum_selected(n);
        self
    }
}
impl RenderOnce for GlassChoiceList {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let role = if self.multiple {
            Role::CheckBox
        } else {
            Role::RadioButton
        };
        let id = self.choices.id().clone();
        self.choices
            .render_items_in(div(), role, w, cx, |i, label, chosen, el, w, cx| {
                let f = w.with_id(id.clone(), |w| motion::state(("mark", i), chosen, w, cx));
                el.flex()
                    .items_center()
                    .min_h(px(44.))
                    .gap(px(12.))
                    .rounded(px(12.))
                    .px(px(10.))
                    .text_color(t.foreground)
                    .when(self.disabled.contains(&i), |el| el.opacity(0.44))
                    .when(!self.disabled.contains(&i), |el| {
                        el.focus_visible(focus).hover(|s| s.bg(t.separator))
                    })
                    .child(
                        row()
                            .justify_center()
                            .size(px(22.))
                            .flex_none()
                            .rounded(px(if self.multiple { 6. } else { 11. }))
                            .border_1()
                            .border_color(t.secondary)
                            .bg(motion::opacity(t.accent, f))
                            .child(div().opacity(f).child(if self.multiple {
                                "✓"
                            } else {
                                "●"
                            })),
                    )
                    .child(div().flex_1().min_w_0().child(label.clone()))
            })
            .flex_col()
            .w_full()
            .role(if self.multiple {
                Role::Group
            } else {
                Role::RadioGroup
            })
            .aria_label(self.label)
    }
}
