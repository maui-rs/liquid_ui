use super::*;
use maui::{
    Modifiers, Role, SystemPreferences, TestAppContext, TouchEvent, TouchId, TouchPhase,
    VisualTestContext,
    accesskit::{Action, ActionData, Node, NodeId, Orientation},
    point,
    prelude::*,
    px, size,
};

#[maui::test]
fn indicator_retargets_without_jumping_and_honors_reduced_motion(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc, time::Duration};
    struct Probe(Rc<Cell<usize>>, Rc<Cell<(f32, f32)>>);
    impl Render for Probe {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let slide = motion::Indicator::sample("selection".into(), self.0.get(), 7, w, cx);
            self.1.set((slide.position, slide.stretch));
            maui::div()
        }
    }
    let index = Rc::new(Cell::new(0));
    let sample = Rc::new(Cell::new((0., 0.)));
    let (_, cx) = cx.add_window_view(|_, _| Probe(index.clone(), sample.clone()));
    let draw = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| w.draw(cx).clear(cx));
        sample.get()
    };
    assert_eq!(draw(cx), (0., 0.));
    cx.executor().advance_clock(Duration::from_secs(3));
    index.set(6);
    assert_eq!(draw(cx), (0., 0.));
    cx.executor().advance_clock(Duration::from_millis(55));
    let (x, stretch) = draw(cx);
    assert!(x > 0. && x < 6. && stretch > 0. && stretch <= 0.10);
    index.set(0);
    assert_eq!(draw(cx), (x, stretch));
    cx.executor().advance_clock(Duration::from_secs(2));
    assert_eq!(draw(cx), (0., 0.));
    cx.update(|_, cx| cx.set_reduce_motion(true));
    index.set(4);
    assert_eq!(draw(cx), (4., 0.));
}

fn node(cx: &mut VisualTestContext, name: &str) -> (NodeId, Node) {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(name))
            .unwrap_or_else(|| panic!("missing {name}"))
            .clone()
    })
}

fn perform(cx: &mut VisualTestContext, label: &str, action: Action, data: Option<ActionData>) {
    let (id, _) = node(cx, label);
    cx.simulate_accessibility_action(id, action, data);
    cx.run_until_parked();
}

#[derive(Default)]
struct Editors(String);
impl Render for Editors {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        column()
            .w(px(300.))
            .child(
                GlassTextField::new("q", "Find", self.0.clone(), move |value, cx| {
                    let _ = view.update(cx, |view, cx| {
                        view.0 = value;
                        cx.notify();
                    });
                })
                .search()
                .max_length(3),
            )
            .child(
                GlassTextField::new("p", "Code", "1234", |_, _| {})
                    .secure()
                    .multiline(3),
            )
            .child(
                GlassTextField::new("r", "User", "Ada", |_, _| panic!("read only"))
                    .read_only(true)
                    .clearable(true),
            )
    }
}

#[maui::test]
fn search_clear_restores_editing_and_password_is_masked(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Editors::default());
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    cx.simulate_click(point(px(80.), px(24.)), Modifiers::none());
    cx.simulate_input("a🦀bc");
    cx.update(|_, cx| assert_eq!(view.read(cx).0, "a🦀b"));
    perform(cx, "Clear Find", Action::Click, None);
    cx.update(|_, cx| assert_eq!(view.read(cx).0, ""));
    cx.simulate_input("new");
    cx.update(|_, cx| assert_eq!(view.read(cx).0, "new"));
    let (_, password) = node(cx, "Code");
    assert_eq!(password.role(), Role::PasswordInput);
    assert_eq!(password.value(), Some("••••"));
    let (_, user) = node(cx, "User");
    assert!(user.is_read_only());
    cx.update(|w, _| {
        assert!(
            w.last_a11y_tree_update()
                .unwrap()
                .nodes
                .iter()
                .all(|(_, n)| { n.value() != Some("1234") && n.label() != Some("Clear User") })
        )
    });
}

#[derive(Default)]
struct Sliders {
    vertical: f64,
    interval: [f64; 2],
    began: usize,
    released: usize,
}

impl Render for Sliders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let start = cx.weak_entity();
        let end = start.clone();
        column()
            .w(px(300.))
            .child(
                GlassSlider::new(
                    "level",
                    "Level",
                    self.vertical,
                    cx.processor(|s, v, _, cx| {
                        s.vertical = v;
                        cx.notify()
                    }),
                )
                .vertical(true)
                .w(px(60.))
                .h(px(200.))
                .step(0.05)
                .on_drag_start(move |_, cx| {
                    let _ = start.update(cx, |s, _| s.began += 1);
                })
                .on_release(move |_, cx| {
                    let _ = end.update(cx, |s, _| s.released += 1);
                }),
            )
            .child(GlassRangeSlider::new(
                "prices",
                "Prices",
                ValueRange::new(0., 100.).step(5.),
                self.interval,
                cx.processor(|s, values, _, cx| {
                    s.interval = values;
                    cx.notify()
                }),
            ))
            .child(
                GlassStepper::new("quantity", "Quantity", 0., |_, _, _| {
                    panic!("disabled action")
                })
                .range(0., 10.),
            )
    }
}

#[maui::test]
fn slider_limits_and_disabled_actions(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Sliders {
        interval: [20., 60.],
        ..Default::default()
    });
    cx.simulate_accessibility_activation();
    assert_eq!(
        node(cx, "Level").1.orientation(),
        Some(Orientation::Vertical)
    );
    assert_eq!(node(cx, "Prices 1").1.max_numeric_value(), Some(60.));
    perform(
        cx,
        "Prices 1",
        Action::SetValue,
        Some(ActionData::NumericValue(90.)),
    );
    cx.update(|_, cx| assert_eq!(view.read(cx).interval, [60., 60.]));
    perform(cx, "Prices 2", Action::Decrement, None);
    cx.update(|_, cx| assert_eq!(view.read(cx).interval, [60., 60.]));
    perform(
        cx,
        "Prices 1",
        Action::SetValue,
        Some(ActionData::NumericValue(31.)),
    );
    assert_eq!(node(cx, "Prices 2").1.min_numeric_value(), Some(30.));
    assert!(node(cx, "Decrease Quantity").1.is_disabled());
    perform(cx, "Decrease Quantity", Action::Click, None);
}

#[maui::test]
fn vertical_slider_taps_drags_and_cancellation(cx: &mut TestAppContext) {
    use TouchPhase::*;
    let (view, cx) = cx.add_window_view(|_, _| Sliders::default());
    cx.simulate_resize(size(px(320.), px(500.)));
    cx.run_until_parked();
    let touch = |cx: &mut VisualTestContext, phase, x, y| {
        cx.simulate_event(TouchEvent {
            id: TouchId(5),
            phase,
            position: point(px(x), px(y)),
            predicted_position: None,
            force: None,
            timestamp: None,
        });
        cx.run_until_parked();
    };
    let check = |cx: &mut VisualTestContext, value: f64, counts| {
        cx.update(|_, cx| {
            let s = view.read(cx);
            assert!(
                (s.vertical - value).abs() < 1e-5,
                "value {} instead of {value}",
                s.vertical
            );
            assert_eq!((s.began, s.released), counts);
        })
    };
    touch(cx, Started, 30., 150.);
    touch(cx, Ended, 30., 150.);
    check(cx, 0.25, (1, 1));
    touch(cx, Started, 30., 150.);
    touch(cx, Moved, 30., 50.);
    touch(cx, Ended, 30., 50.);
    check(cx, 0.75, (2, 2));
    touch(cx, Started, 30., 50.);
    touch(cx, Moved, 150., 80.);
    touch(cx, Ended, 150., 80.);
    check(cx, 0.75, (2, 2));
    touch(cx, Started, 30., 50.);
    touch(cx, Moved, 30., 100.);
    touch(cx, Cancelled, 30., 100.);
    check(cx, 0.5, (3, 2));
}

#[maui::test]
fn nested_scenes_inherit_preferences_and_respect_the_host(cx: &mut TestAppContext) {
    #[derive(maui::IntoElement)]
    struct Sample;
    impl RenderOnce for Sample {
        fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
            let prefs = GlassSettings::current(w, cx);
            assert!(prefs.reduce_motion);
            assert_eq!(prefs.light, [1., 0.]);
            assert_eq!(GlassTheme::current(w).accent, rgba(0xaabbccff));
            assert_eq!(
                prefs.reduce_transparency,
                w.system_preferences().reduce_transparency
            );
            maui::div()
                .id("result")
                .role(Role::Label)
                .aria_label(if prefs.reduce_transparency {
                    "Opaque"
                } else {
                    "Glass"
                })
        }
    }
    struct View;
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            GlassScene::new()
                .settings(GlassSettings {
                    reduce_motion: true,
                    light: [1., 0.],
                    ..Default::default()
                })
                .child(
                    GlassScene::new()
                        .theme(GlassTheme {
                            accent: rgba(0xaabbccff),
                            ..Default::default()
                        })
                        .child(Sample),
                )
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| View);
    cx.simulate_accessibility_activation();
    node(cx, "Glass");
    cx.platform_window()
        .simulate_preferences_change(SystemPreferences {
            reduce_transparency: true,
            ..Default::default()
        });
    cx.run_until_parked();
    node(cx, "Opaque");
}

#[maui::test]
fn filtered_search_preserves_source_indices_and_cancel_keeps_the_query(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Query {
        text: String,
        chosen: Vec<usize>,
        submitted: String,
    }
    impl Render for Query {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let edit = cx.weak_entity();
            let submit = edit.clone();
            GlassScene::new().child(
                GlassAutocomplete::new(
                    "query",
                    "Search",
                    self.text.clone(),
                    ["Lake", "TaHOe", "Hills", "Tahoe"],
                    move |value, cx| {
                        let _ = edit.update(cx, |s, cx| {
                            s.text = value;
                            cx.notify()
                        });
                    },
                )
                .on_select(cx.processor(|s, i, _, cx| {
                    s.chosen.push(i);
                    cx.notify()
                }))
                .on_submit(move |text, _, cx| {
                    let _ = submit.update(cx, |s, _| s.submitted = text.into());
                }),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Query::default());
    cx.simulate_resize(size(px(320.), px(500.)));
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    cx.simulate_click(point(px(70.), px(24.)), Modifiers::none());
    cx.simulate_input("ta");
    cx.run_until_parked();
    assert_eq!(node(cx, "Tahoe").1.role(), Role::ListBoxOption);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(150));
    node(cx, "Tahoe");
    cx.simulate_keystrokes("down escape");
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert!(
            !w.last_a11y_tree_update()
                .unwrap()
                .nodes
                .iter()
                .any(|(_, n)| n.role() == Role::ListBoxOption)
        );
        assert_eq!(view.read(cx).text, "ta");
        assert!(view.read(cx).chosen.is_empty());
    });
    cx.simulate_keystrokes("down down enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).text, "Tahoe");
        assert_eq!(view.read(cx).chosen, [3]);
    });
    perform(cx, "Clear Search", Action::Click, None);
    cx.simulate_input("Moon");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).submitted, "Moon"));
    perform(cx, "Clear Search", Action::Click, None);
    perform(cx, "Hills", Action::Click, None);
    cx.update(|_, cx| assert_eq!(view.read(cx).chosen, [3, 2]));
}

#[maui::test]
fn large_collections_only_build_visible_items(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};
    #[derive(Default)]
    struct Data {
        grid: Rc<Cell<usize>>,
        table: Rc<Cell<usize>>,
    }
    impl Render for Data {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let grid = self.grid.clone();
            let table = self.table.clone();
            grid.set(0);
            table.set(0);
            column()
                .size_full()
                .child(
                    GlassGrid::new("tiles", "Tiles", 100_000, 3, move |_, _, _| {
                        grid.set(grid.get() + 1);
                        maui::div()
                    })
                    .h(px(120.))
                    .tile_height(48.),
                )
                .child(
                    GlassTable::new(
                        "rows",
                        "Rows",
                        [GlassColumn::new("Name", 100.)],
                        100_000,
                        move |_, _, _, _| {
                            table.set(table.get() + 1);
                            maui::div()
                        },
                    )
                    .h(px(200.)),
                )
                .child(
                    GlassGrid::new("empty", "Empty", 0, 0, |_, _, _| -> String {
                        panic!("empty grid")
                    })
                    .h(px(44.)),
                )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Data::default());
    cx.simulate_resize(size(px(320.), px(480.)));
    cx.simulate_accessibility_activation();
    assert_eq!(node(cx, "Rows").1.row_count(), Some(100_001));
    cx.update(|_, cx| {
        let data = view.read(cx);
        assert!(
            (3..=18).contains(&data.grid.get()),
            "{} tiles",
            data.grid.get()
        );
        assert!(
            (2..=5).contains(&data.table.get()),
            "{} cells",
            data.table.get()
        );
    });
}

#[maui::test]
fn sheet_grip_snaps_then_dismisses_while_body_keeps_control(cx: &mut TestAppContext) {
    use maui::MouseButton::Left;
    struct Open;
    impl Render for Open {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            GlassScene::new()
                .settings(GlassSettings {
                    reduce_motion: true,
                    ..Default::default()
                })
                .child(GlassButton::new("open", "Open", |_, w, cx| {
                    GlassPanel::sheet("sheet", "Sheet")
                        .detents([0.5, 0.85])
                        .show(w, cx, |_: Response<()>, _, _| "Content")
                        .detach();
                }))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Open);
    cx.simulate_resize(size(px(360.), px(600.)));
    cx.simulate_accessibility_activation();
    perform(cx, "Open", Action::Click, None);
    let grip = |cx: &mut VisualTestContext| {
        let top =
            node(cx, "Close").1.bounds().unwrap().y0 as f32 / cx.update(|w, _| w.scale_factor());
        top - 15.
    };
    let drag = |cx: &mut VisualTestContext, from: f32, to: f32| {
        let pt = |y| point(px(180.), px(y));
        cx.simulate_mouse_down(pt(from), Left, Modifiers::none());
        cx.simulate_mouse_move(pt(to), Left, Modifiers::none());
        cx.run_until_parked();
        cx.simulate_mouse_up(pt(to), Left, Modifiers::none());
        cx.run_until_parked();
    };
    let start = grip(cx);
    assert!((start - 325.).abs() < 4., "initial {start}");
    drag(cx, start + 100., start + 230.);
    assert!((grip(cx) - start).abs() < 1.);
    drag(cx, start, start - 190.);
    let top = grip(cx);
    assert!((top - 126.).abs() < 4., "expanded {top}");
    drag(cx, top, top + 180.);
    let current = grip(cx);
    assert!((current - start).abs() < 1.);
    drag(cx, current, current + 180.);
    node(cx, "Open");
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert!(
            w.last_a11y_tree_update()
                .unwrap()
                .nodes
                .iter()
                .all(|(_, n)| n.label() != Some("Close"))
        )
    });
}

#[maui::test]
fn full_window_page_responds_to_back_and_escape(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Editors::default());
    cx.platform_window()
        .simulate_preferences_change(SystemPreferences {
            reduce_motion: true,
            ..Default::default()
        });
    cx.simulate_accessibility_activation();
    for key in [false, true] {
        cx.update(|w, cx| {
            GlassPage::new("route", "Detail")
                .push(w, cx, |_: Response<()>, _, _| "Details")
                .detach();
            assert_eq!(w.route_depth(), 1);
        });
        cx.run_until_parked();
        node(cx, "Back");
        if key {
            cx.simulate_keystrokes("escape")
        } else {
            perform(cx, "Back", Action::Click, None)
        }
        cx.run_until_parked();
        cx.update(|w, _| assert_eq!(w.route_depth(), 0));
    }
}

#[maui::test]
fn date_arrows_cross_leap_day_skip_disabled_dates_and_stop_at_the_limit(cx: &mut TestAppContext) {
    struct Dates(Date);
    impl Render for Dates {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            GlassDatePicker::new(
                "calendar",
                "Date",
                self.0,
                cx.processor(|s, next, _, cx| {
                    s.0 = next;
                    cx.notify()
                }),
            )
            .bounds(Date::new(2028, 2, 27).unwrap()..=Date::new(2028, 3, 2).unwrap())
            .selectable(|d| d.day() != 1)
        }
    }
    let leap = Date::new(2028, 2, 29).unwrap();
    let (view, cx) = cx.add_window_view(|_, _| Dates(leap));
    cx.simulate_accessibility_activation();
    perform(cx, "2028-02-29", Action::Focus, None);
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    assert!(node(cx, "2028-03-01").1.is_disabled());
    cx.update(|_, cx| assert_eq!(view.read(cx).0, leap));
    // MAUI buttons activate on key release. simulate_keystrokes sends key-down only.
    let choose = |cx: &mut VisualTestContext, key: &str| {
        cx.simulate_keystrokes(key);
        cx.simulate_keystrokes("enter");
        cx.simulate_event(maui::KeyUpEvent {
            keystroke: maui::Keystroke::parse("enter").unwrap(),
        });
        cx.run_until_parked();
    };
    choose(cx, "right");
    cx.update(|_, cx| assert_eq!(view.read(cx).0, Date::new(2028, 3, 2).unwrap()));
    choose(cx, "left");
    cx.update(|_, cx| assert_eq!(view.read(cx).0, leap));
}
