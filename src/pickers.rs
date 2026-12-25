//! Controlled menu, calendar, time and color selection.
use crate::{
    Date, Glass, GlassMenu, GlassMenuItem, GlassSurface, GlassTheme, Time, column, focus, motion,
    row,
};
use jiff::ToSpan;
use maui::{
    App, ElementId, Rgba, Role, SharedString, StyleRefinement, Window, div, prelude::*, px, rgb, ui,
};
use std::{collections::BTreeSet, ops::RangeInclusive, rc::Rc};

type Change<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// Select one item using a dropdown. The trigger shows the selected label.
#[derive(maui::IntoElement)]
pub struct GlassPicker {
    id: ElementId,
    label: SharedString,
    labels: Vec<SharedString>,
    selected: usize,
    change: Change<usize>,
    disabled: BTreeSet<usize>,
    compact: bool,
    style: StyleRefinement,
}
impl GlassPicker {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            labels: items.into_iter().map(Into::into).collect(),
            selected,
            change: Rc::new(change),
            disabled: Default::default(),
            compact: false,
            style: Default::default(),
        }
    }
    pub fn disabled(mut self, items: impl IntoIterator<Item = usize>) -> Self {
        self.disabled.extend(items);
        self
    }
    pub fn compact(mut self, v: bool) -> Self {
        self.compact = v;
        self
    }
}
impl Styled for GlassPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}
impl RenderOnce for GlassPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let selected = (self.selected < self.labels.len()).then_some(self.selected);
        let mut menu = GlassMenu::new(self.id, self.label)
            .selection(selected, self.compact)
            .w_full();
        if self.compact {
            menu = menu.menu_width(136.);
        }
        menu.style().refine(&self.style);
        menu.items(self.labels.into_iter().enumerate().map(|(i, label)| {
            let change = self.change.clone();
            GlassMenuItem::new(label, move |w, cx| change(i, w, cx))
                .disabled(self.disabled.contains(&i))
        }))
    }
}

#[derive(Clone, Copy)]
struct Calendar {
    cursor: Option<Date>,
    value: Date,
    first: Date,
}
impl Calendar {
    fn new(value: Date) -> Self {
        Self {
            cursor: None,
            value,
            first: value.first_of_month(),
        }
    }
    fn adjacent(self, delta: i32, bounds: &RangeInclusive<Date>) -> Option<Date> {
        let first = self.first.checked_add(delta.months()).ok()?;
        (first <= *bounds.end() && first.last_of_month() >= *bounds.start()).then_some(first)
    }
}

/// A Gregorian calendar that keeps month browsing separate from date selection.
/// Date bounds are inclusive. Crossing a month never changes the selected day.
#[derive(maui::IntoElement)]
pub struct GlassDatePicker {
    id: ElementId,
    label: SharedString,
    value: Date,
    bounds: RangeInclusive<Date>,
    change: Change<Date>,
    monday_first: bool,
    disabled: bool,
    weekdays: [SharedString; 7],
    allowed: Option<Rc<dyn Fn(Date) -> bool>>,
}
impl GlassDatePicker {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Date,
        change: impl Fn(Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            bounds: Date::MIN..=Date::MAX,
            change: Rc::new(change),
            monday_first: false,
            disabled: false,
            weekdays: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"].map(Into::into),
            allowed: None,
        }
    }
    pub fn bounds(mut self, bounds: RangeInclusive<Date>) -> Self {
        assert!(!bounds.is_empty(), "expected ascending date bounds");
        self.bounds = bounds;
        self
    }
    pub fn monday_first(mut self, yes: bool) -> Self {
        self.monday_first = yes;
        self
    }
    /// Seven weekday labels in order, starting with Sunday.
    pub fn weekdays(mut self, names: [impl Into<SharedString>; 7]) -> Self {
        self.weekdays = names.map(Into::into);
        self
    }
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    pub fn selectable(mut self, allowed: impl Fn(Date) -> bool + 'static) -> Self {
        self.allowed = Some(Rc::new(allowed));
        self
    }
}
impl RenderOnce for GlassDatePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = GlassTheme::current(w);
        let value = self.value.clamp(*self.bounds.start(), *self.bounds.end());
        let calendar =
            w.use_keyed_state((self.id.clone(), "month"), cx, |_, _| Calendar::new(value));
        let mut view = *calendar.read(cx);
        if view.value != value
            || view.first > *self.bounds.end()
            || view.first.last_of_month() < *self.bounds.start()
        {
            view = Calendar::new(value);
            calendar.update(cx, |v, _| *v = view);
        }
        let first = view.first;
        let reveal = motion::replacement((self.id.clone(), "month-reveal"), first, w, cx);
        let rtl = w.system_preferences().right_to_left;
        let jump = |delta: i32, name: &'static str, icon: &'static str| {
            let next = view.adjacent(delta, &self.bounds);
            let calendar = calendar.clone();
            let disabled = self.disabled || next.is_none();
            ui::pressable(name, Role::Button, name, disabled, move |_, _, cx| {
                if let Some(next) = next {
                    calendar.update(cx, |state, cx| {
                        state.first = next;
                        state.cursor = None;
                        cx.notify()
                    });
                }
            })
            .size(px(40.))
            .flex_none()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(22.))
            .when(!disabled, |el| {
                el.focus_visible(focus).hover(|s| s.bg(t.selected))
            })
            .when(disabled, |el| el.opacity(0.32))
            .child(icon)
        };
        let header = row()
            .justify_between()
            .child(jump(-12, "Previous year", if rtl { "»" } else { "«" }))
            .child(jump(-1, "Previous month", if rtl { "›" } else { "‹" }))
            .child(
                div()
                    .id("month")
                    .role(Role::Heading)
                    .min_w_0()
                    .truncate()
                    .text_size(px(15.))
                    .opacity(0.45 + 0.55 * reveal)
                    .font_weight(maui::FontWeight::SEMIBOLD)
                    .child(format!("{} / {:02}", first.year(), first.month())),
            )
            .child(jump(1, "Next month", if rtl { "‹" } else { "›" }))
            .child(jump(12, "Next year", if rtl { "«" } else { "»" }));
        let mut labels = self.weekdays;
        labels.rotate_left(usize::from(self.monday_first));
        let header_days = row().text_color(t.secondary).text_size(px(12.)).children(
            labels
                .into_iter()
                .map(|day| row().justify_center().flex_1().h(px(26.)).child(day)),
        );
        let offset = if self.monday_first {
            first.weekday().to_monday_zero_offset()
        } else {
            first.weekday().to_sunday_zero_offset()
        } as usize;
        let days = first.days_in_month() as usize;
        let can_select = |v: Date| {
            !self.disabled
                && self.bounds.contains(&v)
                && self.allowed.as_ref().is_none_or(|allowed| allowed(v))
        };
        let dates: Vec<_> = (1..=days)
            .map(|day| {
                Date::new(first.year(), first.month(), day as i8)
                    .expect("day belongs to calendar month")
            })
            .collect();
        let enabled: Vec<_> = dates.iter().copied().map(can_select).collect();
        // Move a single focus handle between days, including across month
        // boundaries. Moving this cursor must not commit a selection.
        let active = view
            .cursor
            .into_iter()
            .chain([value])
            .find(|day| day.first_of_month() == first && enabled[day.day() as usize - 1])
            .or_else(|| enabled.iter().position(|v| *v).map(|i| dates[i]));
        let handle = w
            .use_keyed_state((self.id.clone(), "day-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let mut grid = column()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label)
            .aria_value(self.value.to_string())
            .aria_disabled(self.disabled)
            .w_full()
            .text_color(t.foreground)
            .child(header)
            .child(header_days);
        // Browsing between short and long months must not move the controls
        // below the calendar. Share the available height among actual weeks.
        let weeks = (days + offset).div_ceil(7);
        for week in 0..weeks {
            let mut line = row().h(px(246. / weeks as f32)).opacity(0.5 + 0.5 * reveal);
            for i in week * 7..week * 7 + 7 {
                let Some(day) = i.checked_sub(offset).filter(|&d| d < days) else {
                    line = line.child(div().flex_1());
                    continue;
                };
                let date = dates[day];
                let selected = date == self.value;
                let emphasis = w.with_id(self.id.clone(), |w| {
                    motion::state(date.to_string(), selected, w, cx)
                });
                let change = self.change.clone();
                let day_focus = handle.clone();
                let click = calendar.clone();
                let mut button = ui::pressable(
                    date.to_string(),
                    Role::Button,
                    date.to_string(),
                    !enabled[day],
                    move |_, w, cx| {
                        day_focus.focus(w, cx);
                        click.update(cx, |state, cx| {
                            state.cursor = Some(date);
                            cx.notify()
                        });
                        change(date, w, cx)
                    },
                )
                .tab_stop(false)
                .when(enabled[day], |el| {
                    el.focus_visible(focus).hover(|s| s.bg(t.selected))
                })
                .aria_selected(selected)
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .when(!enabled[day], |el| el.opacity(0.33));
                if Some(date) == active {
                    let allowed = self.allowed.clone();
                    let bounds = self.bounds.clone();
                    let navigation = calendar.clone();
                    button = button.track_focus(&handle).on_key_down(move |e, w, cx| {
                        if e.keystroke.modifiers.modified() {
                            return;
                        }
                        let key = e.keystroke.key.as_str();
                        let (mut target, step, month_only) = match key {
                            "left" | "right" | "up" | "down" => {
                                let delta: i32 = match key {
                                    "up" => -7,
                                    "down" => 7,
                                    _ if (key == "right") ^ rtl => 1,
                                    _ => -1,
                                };
                                (date.checked_add(delta.days()).ok(), delta, false)
                            }
                            "home" => (Some(date.first_of_month()), 1, true),
                            "end" => (Some(date.last_of_month()), -1, true),
                            "pageup" => (date.checked_add((-1).months()).ok(), -1, true),
                            "pagedown" => (date.checked_add(1.months()).ok(), 1, true),
                            _ => return,
                        };
                        w.prevent_default();
                        cx.stop_propagation();
                        // Bound the search even if the predicate rejects every date.
                        let origin = date.first_of_month();
                        let edge = if month_only {
                            target.map(|d| d.first_of_month())
                        } else {
                            origin.checked_add(step.signum().months()).ok()
                        };
                        while let Some(day) = target {
                            let m = day.first_of_month();
                            if Some(m) != edge && (month_only || m != origin) {
                                break;
                            }
                            if (step < 0 && day < *bounds.start())
                                || (step > 0 && day > *bounds.end())
                            {
                                break;
                            }
                            if bounds.contains(&day) && allowed.as_ref().is_none_or(|f| f(day)) {
                                navigation.update(cx, |s, cx| {
                                    s.first = day.first_of_month();
                                    s.cursor = Some(day);
                                    cx.notify()
                                });
                                break;
                            }
                            target = day.checked_add(step.days()).ok();
                        }
                    });
                }
                line = line.child(
                    button.child(
                        row()
                            .justify_center()
                            .size(px(36.))
                            .max_w_full()
                            .rounded_full()
                            .bg(motion::opacity(t.accent, emphasis))
                            .child((day + 1).to_string()),
                    ),
                );
            }
            grid = grid.child(line);
        }
        grid
    }
}

/// Time of day with a 24-hour or 12-hour clock. Changing one part preserves
/// the remaining parts, including seconds and fractional seconds.
#[derive(maui::IntoElement)]
pub struct GlassTimePicker {
    id: ElementId,
    label: SharedString,
    value: Time,
    change: Change<Time>,
    twelve: bool,
    stride: usize,
    disabled: bool,
}
impl GlassTimePicker {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Time,
        change: impl Fn(Time, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            change: Rc::new(change),
            twelve: false,
            stride: 1,
            disabled: false,
        }
    }
    pub fn twelve_hour(mut self, v: bool) -> Self {
        self.twelve = v;
        self
    }
    pub fn minute_interval(mut self, minutes: usize) -> Self {
        self.stride = minutes.clamp(1, 60);
        self
    }
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
}
fn hour_in_period(hour: usize, pm: bool) -> i8 {
    (hour % 12 + if pm { 12 } else { 0 }) as i8
}
impl RenderOnce for GlassTimePicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let v = self.value;
        let pm = v.hour() >= 12;
        let hour = if self.twelve {
            ((v.hour() + 11) % 12 + 1) as usize
        } else {
            v.hour() as usize
        };
        let hours = if self.twelve { 1..13 } else { 0..24 };
        let mut minutes: Vec<_> = (0..60).step_by(self.stride).collect();
        let minute = v.minute() as usize;
        let m = minutes.binary_search(&minute).unwrap_or_else(|i| {
            minutes.insert(i, minute);
            i
        });
        let labels = |items: &[usize]| items.iter().map(|x| format!("{x:02}")).collect::<Vec<_>>();
        let change = self.change.clone();
        let h = GlassPicker::new(
            "hour",
            format!("{} hour", self.label),
            labels(&hours.clone().collect::<Vec<_>>()),
            hour - hours.start,
            move |i, w, cx| {
                let hour = if self.twelve {
                    hour_in_period(i + 1, pm)
                } else {
                    i as i8
                };
                if let Ok(next) = v.with().hour(hour).build() {
                    change(next, w, cx)
                }
            },
        )
        .disabled((0..hours.len()).filter(|_| self.disabled))
        .compact(true);
        let change = self.change.clone();
        let count = minutes.len();
        let m = GlassPicker::new(
            "minute",
            format!("{} minute", self.label),
            labels(&minutes),
            m,
            move |i, w, cx| {
                if let Ok(next) = v.with().minute(minutes[i] as i8).build() {
                    change(next, w, cx)
                }
            },
        )
        .disabled((0..count).filter(|_| self.disabled))
        .compact(true);
        let mut root = row()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_disabled(self.disabled)
            .gap(px(6.))
            .child(div().flex_1().min_w_0().child(h))
            .child(":")
            .child(div().flex_1().min_w_0().child(m));
        if self.twelve {
            let period = GlassPicker::new(
                "period",
                format!("{} period", self.label),
                ["AM", "PM"],
                usize::from(pm),
                move |i, w, cx| {
                    if let Ok(next) = v.with().hour(hour_in_period(hour, i == 1)).build() {
                        (self.change)(next, w, cx)
                    }
                },
            )
            .disabled((0..2).filter(|_| self.disabled))
            .compact(true);
            root = root.child(div().flex_1().min_w_0().child(period));
        }
        root
    }
}

/// A named palette with an explicit selection mark, roving focus and labels
/// for people who cannot distinguish adjacent colors.
#[derive(maui::IntoElement)]
pub struct GlassColorPicker {
    choices: ui::ChoiceGroup,
    colors: Vec<Rgba>,
    label: SharedString,
    disabled: bool,
}
impl GlassColorPicker {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        palette: impl IntoIterator<Item = (impl Into<SharedString>, Rgba)>,
        value: Rgba,
        change: impl Fn(Rgba, &mut Window, &mut App) + 'static,
    ) -> Self {
        let (labels, colors): (Vec<SharedString>, Vec<_>) = palette
            .into_iter()
            .map(|(name, color)| (name.into(), color))
            .unzip();
        let selected = colors.iter().position(|c| *c == value);
        let values = colors.clone();
        let choices = ui::ChoiceGroup::new(
            id,
            labels,
            ui::Selection::Single(selected),
            move |s, w, cx| {
                if let ui::Selection::Single(Some(i)) = s {
                    change(values[i], w, cx)
                }
            },
        );
        Self {
            choices,
            colors,
            label: label.into(),
            disabled: false,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for GlassColorPicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let choices = if self.disabled {
            self.choices.disabled(0..self.colors.len())
        } else {
            self.choices
        };
        choices
            .render_items_in(
                div(),
                Role::RadioButton,
                w,
                cx,
                |i, _, selected, el, w, cx| {
                    let emphasis = w.with_id(choices.id().clone(), |w| {
                        motion::state(("swatch", i), selected, w, cx)
                    });
                    let color = self.colors[i];
                    let text = if color.r * 0.299 + color.g * 0.587 + color.b * 0.114 > 0.58 {
                        rgb(0x151515)
                    } else {
                        rgb(0xffffff)
                    };
                    el.flex()
                        .items_center()
                        .justify_center()
                        .size(px(44.))
                        .rounded_full()
                        .focus_visible(focus)
                        .child(
                            GlassSurface::new("swatch")
                                .glass(Glass::regular().tint(color).capsule())
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(32.))
                                .rounded_full()
                                .border_2()
                                .border_color(motion::opacity(text, emphasis))
                                .text_color(motion::opacity(text, emphasis))
                                .child("✓"),
                        )
                },
            )
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .aria_disabled(self.disabled)
            .when(self.disabled, |el| el.opacity(0.45))
            .flex_wrap()
    }
}

/// Fine-tune an arbitrary color alongside a palette or independently.
/// The sliders use eight-bit channels and preserve unedited components.
#[derive(maui::IntoElement)]
pub struct GlassColorEditor {
    id: ElementId,
    label: SharedString,
    value: Rgba,
    change: Change<Rgba>,
    alpha: bool,
    disabled: bool,
}
impl GlassColorEditor {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Rgba,
        change: impl Fn(Rgba, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            change: Rc::new(change),
            alpha: true,
            disabled: false,
        }
    }
    pub fn supports_opacity(mut self, enabled: bool) -> Self {
        self.alpha = enabled;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for GlassColorEditor {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let value = self.value;
        let [r, g, b, a] = [value.r, value.g, value.b, value.a].map(|v| (v * 255.).round() as u8);
        let hex = if self.alpha {
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        } else {
            format!("#{r:02X}{g:02X}{b:02X}")
        };
        let theme = GlassTheme::current(w);
        let mut root = column()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label.clone())
            .aria_value(hex.clone())
            .aria_disabled(self.disabled)
            .w_full()
            .gap(px(6.))
            .text_color(theme.foreground)
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        div()
                            .size(px(26.))
                            .bg(value)
                            .rounded_full()
                            .border_1()
                            .border_color(theme.foreground),
                    )
                    .child(div().min_w_0().flex_1().truncate().child(self.label))
                    .child(div().text_size(px(13.)).child(hex)),
            );
        for (i, (name, level, color)) in [
            ("Red", r, 0xec403dbb),
            ("Green", g, 0x119646bb),
            ("Blue", b, 0x007affbb),
            ("Opacity", a, 0x667689bb),
        ]
        .into_iter()
        .take(if self.alpha { 4 } else { 3 })
        .enumerate()
        {
            let change = self.change.clone();
            let slider = crate::GlassSlider::new(i, name, f64::from(level), move |v, w, cx| {
                let mut next = value;
                let channel = match i {
                    0 => &mut next.r,
                    1 => &mut next.g,
                    2 => &mut next.b,
                    _ => &mut next.a,
                };
                *channel = v as f32 / 255.;
                change(next, w, cx)
            })
            .range(0., 255.)
            .step(1.)
            .disabled(self.disabled)
            .glass(Glass::regular().capsule().tint(maui::rgba(color)))
            .child(
                row()
                    .size_full()
                    .px(px(16.))
                    .justify_between()
                    .child(name)
                    .child(level.to_string()),
            );
            root = root.child(slider);
        }
        root
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_navigation_respects_partial_months_and_extremes() {
        let leap = Date::new(2028, 2, 29).unwrap();
        let min = Date::new(2028, 1, 31).unwrap();
        let cal = Calendar::new(leap);
        assert_eq!(cal.first.days_in_month(), 29);
        assert_eq!(cal.adjacent(-1, &(min..=leap)), Some(min.first_of_month()));
        assert_eq!(cal.adjacent(1, &(min..=leap)), None);
        assert!(
            Calendar::new(Date::MIN)
                .adjacent(-1, &(Date::MIN..=Date::MAX))
                .is_none()
        );
        assert!(
            Calendar::new(Date::MAX)
                .adjacent(1, &(Date::MIN..=Date::MAX))
                .is_none()
        );
    }
    #[test]
    fn noon_and_midnight_are_distinct() {
        assert_eq!(hour_in_period(12, false), 0);
        assert_eq!(hour_in_period(12, true), 12);
        assert_eq!(hour_in_period(1, true), 13);
    }
}
