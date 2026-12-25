//! Navigation and tool groups share the window's focus and page machinery.
use crate::{Glass, GlassSettings, GlassSurface, GlassTheme, column, focus, row};
use maui::{
    AnyElement, App, ElementId, Role, SharedString, StyleRefinement, Window, div, prelude::*, px,
    ui,
};
use std::{collections::BTreeSet, rc::Rc};

/// Place related commands on one surface. Plain buttons avoid stacking lenses.
#[derive(maui::IntoElement)]
pub struct GlassToolbar {
    id: ElementId,
    label: SharedString,
    content: Vec<AnyElement>,
    glass: Glass,
    style: StyleRefinement,
}
impl GlassToolbar {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            content: vec![],
            glass: Glass::regular().capsule(),
            style: Default::default(),
        }
    }
    pub fn glass(mut self, glass: Glass) -> Self {
        self.glass = glass;
        self
    }
}
impl ParentElement for GlassToolbar {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.content.extend(items)
    }
}
impl Styled for GlassToolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassToolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut surface = GlassSurface::new("bar")
            .glass(self.glass)
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(4.))
            .p(px(5.))
            .children(self.content);
        surface.style().refine(&self.style);
        div()
            .id(self.id)
            .role(Role::Toolbar)
            .aria_label(self.label)
            .child(surface)
    }
}

/// A navigation title with independent leading and trailing actions.
#[derive(maui::IntoElement)]
pub struct GlassNavigationBar {
    id: ElementId,
    title: SharedString,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    subtitle: Option<SharedString>,
}
impl GlassNavigationBar {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            leading: None,
            trailing: None,
            subtitle: None,
        }
    }
    pub fn subtitle(mut self, text: impl Into<SharedString>) -> Self {
        self.subtitle = Some(text.into());
        self
    }
    pub fn leading(mut self, child: impl IntoElement) -> Self {
        self.leading = Some(child.into_any_element());
        self
    }
    pub fn trailing(mut self, child: impl IntoElement) -> Self {
        self.trailing = Some(child.into_any_element());
        self
    }
}
impl RenderOnce for GlassNavigationBar {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        row()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(self.title.clone())
            .w_full()
            .flex_none()
            .gap(px(10.))
            .min_h(px(52.))
            .text_color(t.foreground)
            .children(self.leading)
            .child(
                column()
                    .id("title")
                    .role(Role::Heading)
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .child(
                        div()
                            .max_w_full()
                            .truncate()
                            .font_weight(maui::FontWeight::SEMIBOLD)
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |el, note| {
                        el.child(
                            div()
                                .max_w_full()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(t.secondary)
                                .child(note),
                        )
                    }),
            )
            .children(self.trailing)
    }
}

/// A vertical navigation list with a single tab stop and disabled destinations.
#[derive(maui::IntoElement)]
pub struct GlassSidebar {
    choices: ui::ChoiceGroup,
    label: SharedString,
    icons: Vec<AnyElement>,
    disabled: BTreeSet<usize>,
    style: StyleRefinement,
}
impl GlassSidebar {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        index: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let labels: Vec<_> = items.into_iter().map(Into::into).collect();
        let selected = (!labels.is_empty()).then_some(index.min(labels.len().saturating_sub(1)));
        let choices = ui::ChoiceGroup::new(
            id,
            labels,
            ui::Selection::Single(selected),
            move |s, w, cx| {
                if let ui::Selection::Single(Some(i)) = s {
                    change(i, w, cx)
                }
            },
        );
        Self {
            choices,
            label: label.into(),
            icons: vec![],
            disabled: Default::default(),
            style: Default::default(),
        }
    }
    pub fn icons(mut self, icons: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.icons = icons
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect();
        self
    }
    pub fn disabled(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.disabled.extend(indices);
        self.choices = self.choices.disabled(self.disabled.iter().copied());
        self
    }
}
impl Styled for GlassSidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassSidebar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let mut icons = self.icons.into_iter();
        let id = self.choices.id().clone();
        let menu = self
            .choices
            .render_items(Role::Tab, w, cx, |i, label, selected, el| {
                el.flex()
                    .items_center()
                    .min_h(px(44.))
                    .gap(px(10.))
                    .px(px(12.))
                    .rounded(px(14.))
                    .when(selected, |el| {
                        el.bg(t.selected).font_weight(maui::FontWeight::SEMIBOLD)
                    })
                    .when(self.disabled.contains(&i), |el| el.opacity(0.42))
                    .when(!self.disabled.contains(&i), |el| {
                        el.focus_visible(focus).hover(|s| s.bg(t.separator))
                    })
                    .children(icons.next())
                    .child(div().min_w_0().truncate().child(label.clone()))
            })
            .role(Role::TabList)
            .aria_label(self.label)
            .flex_col()
            .gap(px(3.))
            .min_h_0()
            .overflow_y_scroll();
        let mut panel = GlassSurface::new((id, "sidebar"))
            .glass(Glass::regular().rounded(22.))
            .p(px(8.))
            .text_color(t.foreground)
            .child(menu);
        panel.style().refine(&self.style);
        panel
    }
}

/// Swipe between lazily built pages or choose a page with the keyboard and page dots.
#[derive(maui::IntoElement)]
pub struct GlassPager {
    pages: ui::PageView,
    dots: ui::ChoiceGroup,
    label: SharedString,
    style: StyleRefinement,
}
impl GlassPager {
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
        build: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let id = id.into();
        let labels: Vec<_> = labels.into_iter().map(Into::into).collect();
        let count = labels.len();
        let index = selected.min(count.saturating_sub(1));
        let change = Rc::new(change);
        let tap = change.clone();
        let dots = ui::ChoiceGroup::new(
            (id.clone(), "pages"),
            labels,
            ui::Selection::Single((count > 0).then_some(index)),
            move |s, w, cx| {
                if let ui::Selection::Single(Some(i)) = s {
                    tap(i, w, cx)
                }
            },
        );
        let pages = ui::PageView::new(id, count, index, build, move |i, w, cx| change(i, w, cx));
        Self {
            pages,
            dots,
            label: label.into(),
            style: Default::default(),
        }
    }
    pub fn progress(mut self, progress: &ui::PageProgress) -> Self {
        self.pages = self.pages.progress(progress);
        self
    }
}
impl Styled for GlassPager {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassPager {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let motion = GlassSettings::current(w, cx).motion();
        let dots = self
            .dots
            .render_items(Role::Tab, w, cx, |_, _, selected, el| {
                el.flex()
                    .items_center()
                    .justify_center()
                    .h(px(44.))
                    .w(px(32.))
                    .rounded_full()
                    .focus_visible(focus)
                    .child(
                        div()
                            .h(px(8.))
                            .w(px(if selected { 20. } else { 8. }))
                            .rounded_full()
                            .bg(if selected { t.foreground } else { t.selected }),
                    )
            })
            .role(Role::TabList)
            .aria_label(self.label)
            .justify_center()
            .flex_none();
        let mut root = column()
            .w_full()
            .h(px(210.))
            .flex_none()
            .child(div().min_h_0().flex_1().child(self.pages.motion(motion)))
            .child(dots);
        root.style().refine(&self.style);
        root
    }
}

type DestinationChange = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// Navigation that collapses a sidebar into a menu when the content no longer fits.
/// Supply the parent's available width for embedded layouts.
#[derive(maui::IntoElement)]
pub struct GlassSplitView {
    id: ElementId,
    label: SharedString,
    items: Vec<SharedString>,
    selected: usize,
    change: DestinationChange,
    width: Option<f32>,
    sidebar: f32,
    minimum: f32,
    detail: AnyElement,
    disabled: BTreeSet<usize>,
}
impl GlassSplitView {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
        detail: impl IntoElement,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected,
            change: Box::new(change),
            width: None,
            sidebar: 184.,
            minimum: 350.,
            detail: detail.into_any_element(),
            disabled: BTreeSet::new(),
        }
    }
    pub fn available_width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.));
        self
    }
    pub fn sidebar_width(mut self, width: f32) -> Self {
        self.sidebar = width.max(100.);
        self
    }
    pub fn min_detail_width(mut self, width: f32) -> Self {
        self.minimum = width.max(100.);
        self
    }
    pub fn disabled(mut self, items: impl IntoIterator<Item = usize>) -> Self {
        self.disabled.extend(items);
        self
    }
}
impl RenderOnce for GlassSplitView {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let width = self
            .width
            .unwrap_or_else(|| f32::from(w.fully_visible_bounds().size.width));
        let selected = self.selected.min(self.items.len().saturating_sub(1));
        let compact = width < self.sidebar + self.minimum + 22.;
        let root = if compact {
            column().gap(px(12.)).child(
                crate::GlassPicker::new("picker", self.label, self.items, selected, self.change)
                    .disabled(self.disabled),
            )
        } else {
            row().items_start().gap(px(22.)).child(
                GlassSidebar::new("sidebar", self.label, self.items, selected, self.change)
                    .disabled(self.disabled)
                    .w(px(self.sidebar))
                    .flex_none(),
            )
        };
        root.id(self.id).w(px(width)).max_w_full().child(
            div()
                .id("detail")
                .min_w_0()
                .when(!compact, |el| el.flex_1())
                .child(self.detail),
        )
    }
}

/// A full-window route with a navigation bar and automatic safe-area insets.
/// The route shares MAUI's Back, Escape, focus restoration and typed results.
pub struct GlassPage {
    id: ElementId,
    title: SharedString,
    back: SharedString,
    glass: Glass,
}

impl GlassPage {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            back: "Back".into(),
            glass: Glass::regular().rounded(0.).tint(maui::rgba(0x0c172def)),
        }
    }
    pub fn back_label(mut self, label: impl Into<SharedString>) -> Self {
        self.back = label.into();
        self
    }
    pub fn glass(mut self, glass: Glass) -> Self {
        self.glass = glass;
        self
    }
    /// Build the page's content below the navigation bar. The body receives
    /// the remaining height so it may host a list, a grid or a custom scroller.
    pub fn push<T: 'static, E: IntoElement>(
        self,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> E + 'static,
    ) -> ui::Presentation<T> {
        w.push_route(cx, move |done, w, cx| {
            let spring = GlassSettings::current(w, cx).motion();
            let progress = done.transition(spring, spring, w, cx);
            let closing = done.is_closing();
            let visible = w.fully_visible_bounds();
            let viewport = w.viewport_size();
            let rtl = w.system_preferences().right_to_left;
            let back = done.clone();
            let bar = GlassNavigationBar::new("title", self.title.clone())
                .leading(
                    crate::GlassButton::new("back", self.back.clone(), move |_, w, _| {
                        back.dismiss(w);
                    })
                    .size(px(44.))
                    .child(if rtl { "›" } else { "‹" }),
                )
                .trailing(div().w(px(44.)));
            let page = GlassSurface::new("page")
                .glass(self.glass)
                .size_full()
                .flex()
                .flex_col()
                .text_color(GlassTheme::current(w).foreground)
                .pt(visible.top() + px(8.))
                .pb((viewport.height - visible.bottom()).max(px(0.)))
                .pl(visible.left())
                .pr((viewport.width - visible.right()).max(px(0.)))
                .child(div().px(px(12.)).child(bar))
                .child(div().min_h_0().flex_1().child(build(done.clone(), w, cx)));
            ui::Modal::new(self.id.clone(), self.title.clone(), page, move |w, _| {
                done.dismiss(w);
            })
            .placement(ui::ModalPlacement::FullScreen)
            .dismiss_outside(false)
            .exiting(closing)
            .panel_transform(
                maui::point(if rtl { progress - 1. } else { 1. - progress }, 0.),
                1.,
            )
            .scrim(maui::rgba(0x00000000))
        })
    }
}
