//! Text suggestions reuse MAUI's listbox state, editor and keyboard handling.
use crate::{Glass, GlassSurface, GlassTextField, GlassTheme, Suggestions, motion, row};
use maui::{
    App, ElementId, MouseButton, Role, SharedString, StyleRefinement, Window, div, prelude::*, px,
    rgba, ui, uniform_list,
};
use std::rc::Rc;

type Edit = Rc<dyn Fn(String, &mut App)>;
type Select = Box<dyn Fn(usize, &mut Window, &mut App)>;
type Submit = Box<dyn Fn(&str, &mut Window, &mut App)>;

const PAGE: usize = 5;

/// Controlled search with keyboard and touch suggestions. Store [Suggestions]
/// in your model and pass a clone to reuse its index for large collections.
#[derive(maui::IntoElement)]
pub struct GlassAutocomplete {
    id: ElementId,
    label: SharedString,
    value: String,
    source: Suggestions,
    change: Edit,
    select: Option<Select>,
    submit: Option<Submit>,
    disabled: bool,
    limit: usize,
    style: StyleRefinement,
}
impl GlassAutocomplete {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<String>,
        source: impl Into<Suggestions>,
        change: impl Fn(String, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            source: source.into(),
            change: Rc::new(change),
            select: None,
            submit: None,
            disabled: false,
            limit: usize::MAX,
            style: Default::default(),
        }
    }
    /// Receives the original source index, even for duplicate labels.
    pub fn on_select(mut self, action: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Box::new(action));
        self
    }
    /// Submit free text when no suggestion is highlighted.
    pub fn on_submit(mut self, action: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.submit = Some(Box::new(action));
        self
    }
    pub fn limit(mut self, count: usize) -> Self {
        self.limit = count;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}
impl Styled for GlassAutocomplete {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassAutocomplete {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = GlassTheme::current(w);
        let focus = w
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let state = w.use_keyed_state((self.id.clone(), "matches"), cx, |w, cx| {
            cx.on_focus(&focus, w, |s: &mut ui::ListBoxState, _, cx| {
                s.show(0);
                cx.notify()
            })
            .detach();
            cx.on_blur(&focus, w, |s: &mut ui::ListBoxState, _, cx| {
                s.close();
                cx.notify()
            })
            .detach();
            ui::ListBoxState::default()
        });
        let focused = !self.disabled && focus.is_focused(w);
        let matches = if focused {
            state.update(cx, |s, cx| {
                s.options(&self.source, &self.value, self.limit, cx)
            })
        } else {
            None
        };
        let count = matches.as_ref().map_or(0, ui::SuggestionMatches::len);
        let expanded = count > 0;
        let progress = motion::state((self.id.clone(), "open"), expanded, w, cx);
        // The editor and keyboard only see current results. Keep the previous
        // immutable snapshot just long enough to paint the exit transition.
        let visible = w.with_global_id((self.id.clone(), "visible-results").into(), |id, w| {
            w.with_element_state_mut::<Option<ui::SuggestionMatches>, _>(id, |slot, _| {
                let snapshot = slot.get_or_insert_default();
                if expanded || progress == 0. || self.disabled {
                    *snapshot = matches.filter(|m| !m.is_empty());
                }
                snapshot.clone()
            })
        });
        let edit_change = self.change.clone();
        let edit_state = state.clone();
        let mut field =
            GlassTextField::new("input", self.label.clone(), self.value, move |text, cx| {
                edit_state.update(cx, |s, cx| {
                    s.show(0);
                    cx.notify()
                });
                edit_change(text, cx)
            })
            .search()
            .disabled(self.disabled)
            .track_focus(&focus);
        let mut root = div()
            .relative()
            .id(self.id.clone())
            .role(Role::ComboBox)
            .aria_label(self.label.clone())
            .aria_expanded(expanded)
            .aria_disabled(self.disabled)
            .w_full()
            .flex_none()
            .min_w_0();
        root.style().refine(&self.style);
        if !expanded && let Some(submit) = self.submit {
            field = field.on_submit(submit);
        }
        if let Some(options) = visible {
            let count = options.len();
            let tracker = state.clone();
            let labels = options.clone();
            let active = state.read(cx).highlighted().unwrap_or(0).min(count - 1);
            let commit = Rc::new(move |i: usize, w: &mut Window, cx: &mut App| {
                let Some(index) = options.source_index(i) else {
                    return;
                };
                let text = options.get(i).unwrap().to_string();
                tracker.update(cx, |s, cx| {
                    s.close();
                    cx.notify()
                });
                (self.change)(text, cx);
                if let Some(select) = &self.select {
                    select(index, w, cx)
                }
            });
            if expanded {
                let choose = commit.clone();
                field = field.on_submit(move |_, w, cx| choose(active, w, cx));
            }

            let list = uniform_list("suggestions", count, move |range, _, _| {
                range
                    .map(|i| {
                        let text = labels.get(i).unwrap().clone();
                        let choose = commit.clone();
                        row()
                            .id(i)
                            .role(Role::ListBoxOption)
                            .aria_label(text.clone())
                            .aria_selected(active == i)
                            .aria_position_in_set(i + 1)
                            .aria_size_of_set(count)
                            .h(px(44.))
                            .px(px(12.))
                            .rounded(px(13.))
                            .cursor_pointer()
                            .when(i == active, |el| {
                                el.aria_active_descendant().bg(theme.selected)
                            })
                            .hover(|s| s.bg(theme.separator))
                            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                                w.prevent_default();
                                cx.stop_propagation()
                            })
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                choose(i, w, cx)
                            })
                            .child(div().truncate().child(text))
                    })
                    .collect()
            })
            .track_scroll(state.read(cx).scroll())
            .size_full();
            let surface = GlassSurface::new("panel")
                .glass(Glass::regular().rounded(19.).tint(rgba(0x142039ab)))
                .size_full()
                .text_color(theme.foreground)
                .p(px(6.))
                .opacity(progress)
                .child(
                    div()
                        .id("results")
                        .role(Role::ListBox)
                        .aria_label(self.label)
                        .size_full()
                        .child(list),
                );
            let dismiss = state.clone();
            let popup = ui::dropdown(px(count.min(PAGE) as f32 * 44. + 12.), surface);
            root = root.child(motion::popup(popup, expanded, move |_, cx| {
                dismiss.update(cx, |s, cx| {
                    s.close();
                    cx.notify()
                })
            }));
        }
        if focused {
            if state.read(cx).highlighted().is_none() {
                let reopen = state.clone();
                root = root.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    reopen.update(cx, |s, cx| {
                        s.show(0);
                        cx.notify()
                    })
                });
            }
            root = root.on_key_down(move |e, w, cx| {
                if e.keystroke.modifiers.modified() || w.default_prevented() {
                    return;
                }
                let key = e.keystroke.key.as_str();
                state.update(cx, |s, cx| {
                    if s.highlighted().is_none() && matches!(key, "down" | "up") {
                        s.show(0);
                    } else if !s.navigate(key, count, PAGE, true) {
                        return;
                    }
                    w.prevent_default();
                    cx.stop_propagation();
                    cx.notify()
                });
            });
        }
        root.child(field)
    }
}
