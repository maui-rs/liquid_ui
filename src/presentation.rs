//! Anchored commands and window-owned presentations.
use crate::{
    Glass, GlassButton, GlassButtonStyle, GlassSettings, GlassSurface, GlassTheme, column, focus,
    motion, row, scene::Layer,
};
use maui::{
    AnyElement, App, ElementId, Entity, Role, ScrollHandle, SharedString, StyleRefinement, Window,
    div, point, prelude::*, px, rgba, ui,
};
use std::rc::Rc;

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// An action in a menu. Disabled entries are excluded from keyboard navigation.
#[derive(Clone)]
pub struct GlassMenuItem {
    label: SharedString,
    action: Action,
    disabled: bool,
    destructive: bool,
    checked: Option<bool>,
}
impl GlassMenuItem {
    pub fn new(
        label: impl Into<SharedString>,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            action: Rc::new(action),
            disabled: false,
            destructive: false,
            checked: None,
        }
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }
}

#[derive(Default)]
struct MenuState {
    index: Option<usize>,
    scroll: ScrollHandle,
}
fn highlight(state: &Entity<MenuState>, index: Option<usize>, cx: &mut App) {
    state.update(cx, |s, cx| {
        if let Some(i) = index {
            if s.index.is_none() {
                s.scroll.scroll_to_top_of_item(i.saturating_sub(3));
            } else {
                s.scroll.scroll_to_item(i);
            }
        }
        s.index = index;
        cx.notify();
    });
}
fn next_item(items: &[GlassMenuItem], current: Option<usize>, backwards: bool) -> Option<usize> {
    let n = items.len();
    (0..n)
        .map(|i| {
            if backwards {
                (current.unwrap_or(n) + n - 1 - i) % n
            } else {
                (current.map_or(0, |j| j + 1) + i) % n
            }
        })
        .find(|&i| !items[i].disabled)
}
fn activate(state: &Entity<MenuState>, item: &GlassMenuItem, w: &mut Window, cx: &mut App) {
    if !item.disabled && state.read(cx).index.is_some() {
        highlight(state, None, cx);
        (item.action)(w, cx);
    }
}

/// A button that opens a viewport-aware menu. Escape, Tab, Back and outside clicks close it.
#[derive(maui::IntoElement)]
pub struct GlassMenu {
    id: ElementId,
    label: SharedString,
    items: Vec<GlassMenuItem>,
    width: f32,
    disabled: bool,
    selected: Option<usize>,
    picker: bool,
    compact: bool,
    style: StyleRefinement,
    content: Option<AnyElement>,
}
impl GlassMenu {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: vec![],
            width: 232.,
            disabled: false,
            selected: None,
            picker: false,
            compact: false,
            style: Default::default(),
            content: None,
        }
    }
    pub fn item(mut self, item: GlassMenuItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = GlassMenuItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }
    pub fn menu_width(mut self, width: f32) -> Self {
        self.width = width.max(84.);
        self
    }
    pub fn trigger(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
    pub(crate) fn selection(mut self, index: Option<usize>, compact: bool) -> Self {
        self.picker = true;
        self.selected = index;
        self.compact = compact && index.is_some();
        self
    }
}
impl Styled for GlassMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassMenu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let items: Rc<[GlassMenuItem]> = self.items.into();
        let state = w.use_keyed_state((self.id.clone(), "menu-state"), cx, |_, _| {
            MenuState::default()
        });
        let enabled = |i: &usize| items.get(*i).is_some_and(|item| !item.disabled);
        let default = self
            .selected
            .filter(enabled)
            .or_else(|| next_item(&items, None, false))
            .filter(|_| !self.disabled);
        let disabled = default.is_none();
        let active = state
            .read(cx)
            .index
            .and_then(|i| Some(i).filter(enabled).or(default))
            .filter(|_| !disabled);
        if active != state.read(cx).index {
            state.update(cx, |s, _| s.index = active);
        }
        let open = active.is_some();
        let progress = motion::state((self.id.clone(), "popup"), open, w, cx);
        let trigger = state.clone();
        let handle = w
            .use_keyed_state((self.id.clone(), "menu-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let focus_handle = handle.clone();
        let bg = Layer::new(self.id.clone(), Glass::regular().capsule()).element(w, cx);
        let selected = self
            .selected
            .and_then(|i| items.get(i))
            .map(|item| item.label.clone());
        let mut anchor = ui::pressable(
            self.id.clone(),
            Role::Button,
            self.label.clone(),
            disabled,
            move |_, w, cx| {
                focus_handle.focus(w, cx);
                let next = if trigger.read(cx).index.is_some() {
                    None
                } else {
                    default
                };
                highlight(&trigger, next, cx)
            },
        )
        .aria_expanded(open)
        .when_some(selected.clone(), |el, s| el.aria_value(s))
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .min_h(px(46.))
        .rounded_full()
        .px(px(if self.compact { 6. } else { 15. }))
        .gap(px(if self.compact { 4. } else { 9. }))
        .text_color(t.foreground)
        .when(!disabled, |el| {
            el.track_focus(&handle)
                .focus_visible(focus)
                .hover(|s| s.bg(t.separator))
        })
        .when(disabled, |el| el.opacity(0.45))
        .child(bg);
        anchor.style().refine(&self.style);
        anchor = if let Some(content) = self.content {
            anchor.child(content)
        } else {
            let reveal = motion::replacement((self.id.clone(), "value"), self.selected, w, cx);
            anchor
                .when(!self.compact, |el| {
                    el.child(div().min_w_0().truncate().child(self.label.clone()))
                })
                .when_some(selected, |el, v| {
                    el.when(!self.compact, |el| el.child(div().flex_1().min_w_0()))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .opacity(0.45 + 0.55 * reveal)
                                .when(!self.compact, |v| v.text_color(t.secondary))
                                .child(v),
                        )
                })
                .child(motion::chevron(
                    std::f32::consts::PI * (0.5 - progress),
                    t.secondary,
                ))
        };
        if open || (progress > 0. && !disabled) {
            let scroll = state.read(cx).scroll.clone();
            let mut list = column()
                .id("menu-items")
                .role(if self.picker {
                    Role::ListBox
                } else {
                    Role::Menu
                })
                .aria_label(self.label)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&scroll);
            for (i, item) in items.iter().enumerate() {
                let disabled = item.disabled || !open;
                let selected = self.picker && self.selected == Some(i);
                let role = if self.picker {
                    Role::ListBoxOption
                } else if item.checked.is_some() {
                    Role::MenuItemCheckBox
                } else {
                    Role::MenuItem
                };
                let state = state.clone();
                let command = item.clone();
                let emphasis = w.with_id(self.id.clone(), |w| {
                    motion::state(("menu-highlight", i), active == Some(i), w, cx)
                });
                let mut entry =
                    ui::pressable(i, role, item.label.clone(), disabled, move |_, w, cx| {
                        activate(&state, &command, w, cx)
                    })
                    .tab_stop(false)
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap(px(7.))
                    .rounded(px(12.))
                    .h(px(44.))
                    .px(px(10.))
                    .when(self.picker, |el| el.aria_selected(selected))
                    .when_some(item.checked, |el, checked| {
                        el.aria_toggled(if checked {
                            maui::Toggled::True
                        } else {
                            maui::Toggled::False
                        })
                    })
                    .bg(motion::opacity(t.selected, emphasis))
                    .when(active == Some(i), |el| el.aria_active_descendant())
                    .when(item.disabled, |el| el.opacity(0.43))
                    .when(!disabled, |el| el.hover(|s| s.bg(t.separator)))
                    .when(item.destructive, |el| el.text_color(maui::rgb(0xffaea9)));
                if self.picker || item.checked.is_some() {
                    entry = entry.child(div().w(px(18.)).child(
                        if selected || item.checked == Some(true) {
                            "✓"
                        } else {
                            ""
                        },
                    ));
                }
                list =
                    list.child(entry.child(div().min_w_0().truncate().child(item.label.clone())));
            }
            let panel = GlassSurface::new("popup")
                .glass(Glass::regular().rounded(20.).tint(rgba(0x142039ab)))
                .size_full()
                .p(px(6.))
                .opacity(progress)
                .child(list);
            let dismiss = state.clone();
            let popup = ui::dropdown(px((items.len() as f32 * 44. + 12.).min(332.)), panel)
                .width(px(self.width))
                .allow_overlap(true);
            anchor = anchor.child(motion::popup(popup, open, move |_, cx| {
                highlight(&dismiss, None, cx)
            }));
        }
        anchor.capture_key_down(move |e, w, cx| {
            if disabled {
                return;
            }
            let key = e.keystroke.key.as_str();
            if key == "tab" {
                if open {
                    highlight(&state, None, cx);
                }
                return;
            }
            if e.keystroke.modifiers.modified() {
                return;
            }
            match key {
                "home" | "end" if !open => return,
                "down" | "up" | "home" | "end" => {
                    let from = if matches!(key, "home" | "end") {
                        None
                    } else {
                        active
                    };
                    let next = next_item(&items, from, matches!(key, "up" | "end"));
                    highlight(&state, next, cx);
                }
                "escape" if open => highlight(&state, None, cx),
                "enter" | "space" if open => {
                    if let Some(i) = active {
                        activate(&state, &items[i], w, cx);
                    }
                }
                _ => return,
            }
            w.prevent_default();
            cx.stop_propagation();
        })
    }
}

/// Placement of a window-owned glass panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassPresentation {
    Dialog,
    Sheet,
    Alert,
}

/// Configure a modal dialog, a bottom sheet or a confirmation prompt.
/// The builder receives a one-shot response and is invoked again on redraw.
pub struct GlassPanel {
    id: ElementId,
    title: SharedString,
    placement: GlassPresentation,
    width: f32,
    outside: bool,
    sheet: crate::sheet::Sheet,
    glass: Glass,
    position: Option<maui::Point<maui::Pixels>>,
}
impl GlassPanel {
    pub fn dialog(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            placement: GlassPresentation::Dialog,
            width: 396.,
            outside: true,
            sheet: crate::sheet::Sheet::default(),
            glass: Glass::regular().rounded(30.).tint(rgba(0x14203996)),
            position: None,
        }
    }
    /// Place a dismissible popover at a point in window coordinates.
    pub fn popover(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        at: maui::Point<maui::Pixels>,
    ) -> Self {
        Self {
            position: Some(at),
            width: 312.,
            ..Self::dialog(id, title)
        }
    }
    pub fn sheet(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            placement: GlassPresentation::Sheet,
            width: 540.,
            ..Self::dialog(id, title)
        }
        .draggable(true)
    }
    /// Set resting heights as fractions of the usable window. Sheets start
    /// at the lowest stop and otherwise size themselves to their content.
    pub fn detents(mut self, heights: impl IntoIterator<Item = f32>) -> Self {
        self.sheet.detents(heights);
        self
    }
    /// Enable dragging the top of a sheet to resize or dismiss it.
    pub fn draggable(mut self, enabled: bool) -> Self {
        self.sheet.draggable = enabled;
        self
    }
    pub fn alert(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            placement: GlassPresentation::Alert,
            width: 344.,
            outside: false,
            ..Self::dialog(id, title)
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.);
        self
    }
    pub fn dismiss_outside(mut self, v: bool) -> Self {
        self.outside = v;
        self
    }
    pub fn glass(mut self, v: Glass) -> Self {
        self.glass = v;
        self
    }
    pub fn show<T: 'static, E: IntoElement>(
        self,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> E + 'static,
    ) -> ui::Presentation<T> {
        w.present_surface(cx, move |done, w, cx| {
            let t = GlassTheme::current(w);
            let spring = GlassSettings::current(w, cx).motion();
            let progress = done.transition(spring, spring, w, cx);
            let viewport = w.fully_visible_bounds().size;
            let sheet = self.placement == GlassPresentation::Sheet;
            let size = (viewport.width - px(24.)).max(px(0.)).min(px(self.width));
            let exit = done.is_closing();
            let body = build(done.clone(), w, cx);
            let limit = (viewport.height - px(32.)).max(px(0.));
            let panel = GlassSurface::new("panel")
                .glass(self.glass)
                .w(size)
                .max_h(limit)
                .flex()
                .flex_col()
                .text_color(t.foreground)
                .p(px(18.))
                .gap(px(13.))
                .when(sheet, |el| {
                    self.sheet
                        .layout(el, self.id.clone(), limit, done.clone(), w, cx)
                })
                .child(
                    row()
                        .gap(px(10.))
                        .flex_none()
                        .child(
                            div()
                                .id("title")
                                .role(Role::Heading)
                                .min_w_0()
                                .flex_1()
                                .font_weight(maui::FontWeight::SEMIBOLD)
                                .text_size(px(20.))
                                .child(self.title.clone()),
                        )
                        .when(self.placement != GlassPresentation::Alert, |el| {
                            let close = done.clone();
                            el.child(
                                GlassButton::new("close", "Close", move |_, w, _| {
                                    close.dismiss(w);
                                })
                                .button_style(GlassButtonStyle::Plain)
                                .size(px(44.))
                                .child("×"),
                            )
                        }),
                )
                .child(
                    column()
                        .id("body")
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(body),
                );
            let mut scrim = rgba(0x07101d88);
            scrim.a *= progress;
            if self.position.is_some() {
                scrim.a = 0.;
            }
            ui::Modal::new(
                self.id.clone(),
                self.title.clone(),
                div().pb(px(if sheet { 12. } else { 0. })).child(panel),
                move |w, _| {
                    done.dismiss(w);
                },
            )
            .role(if self.placement == GlassPresentation::Alert {
                Role::AlertDialog
            } else {
                Role::Dialog
            })
            .placement(if let Some(at) = self.position {
                ui::ModalPlacement::At(at)
            } else if sheet {
                ui::ModalPlacement::Bottom
            } else {
                ui::ModalPlacement::Center
            })
            .dismiss_outside(self.outside)
            .scrim(scrim)
            .exiting(exit)
            .panel_transform(
                point(0., (1. - progress) * if sheet { 1. } else { 0.12 }),
                progress,
            )
        })
    }
    /// Confirm explicitly. Escape and Back cancel without invoking the action.
    pub fn confirm(
        self,
        w: &mut Window,
        cx: &mut App,
        message: impl Into<SharedString>,
        cancel: impl Into<SharedString>,
        accept: impl Into<SharedString>,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ui::Presentation<bool> {
        let (message, cancel, accept) = (message.into(), cancel.into(), accept.into());
        let action = Rc::new(action);
        self.show(w, cx, move |response, w, _| {
            let reject = response.clone();
            let action = action.clone();
            let narrow = w.fully_visible_bounds().size.width < px(360.);
            column().gap(px(18.)).child(message.clone()).child(
                div()
                    .flex()
                    .gap(px(8.))
                    .when(narrow, |el| el.flex_col())
                    .child(
                        GlassButton::new("cancel", cancel.clone(), move |_, w, _| {
                            reject.finish(false, w);
                        })
                        .when(!narrow, |el| el.flex_1()),
                    )
                    .child(
                        GlassButton::new("accept", accept.clone(), move |_, w, cx| {
                            if response.finish(true, w) {
                                action(w, cx)
                            }
                        })
                        .prominent()
                        .when(!narrow, |el| el.flex_1()),
                    ),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_skips_disabled_and_wraps() {
        let items = [true, false, true, false]
            .map(|disabled| GlassMenuItem::new("item", |_, _| {}).disabled(disabled));
        assert_eq!(next_item(&items, None, false), Some(1));
        assert_eq!(next_item(&items, Some(1), true), Some(3));
        assert_eq!(next_item(&items, Some(3), false), Some(1));
        assert_eq!(next_item(&[], None, true), None);
    }
}
