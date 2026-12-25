use super::*;
use maui::{
    AppContext, HeadlessAppContext, TestAppContext, VisualTestContext, accesskit::Action, size,
};

fn activate(cx: &mut VisualTestContext, label: &str) {
    let id = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(label))
            .unwrap_or_else(|| panic!("missing control {label}"))
            .0
    });
    cx.simulate_accessibility_action(id, Action::Click, None);
    cx.run_until_parked();
}

#[maui::test]
fn controls_keep_their_state_across_pages(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| AppView {
        preferences: GlassSettings {
            reduce_motion: true,
            ..Default::default()
        },
        ..Default::default()
    });
    cx.simulate_resize(size(px(360.), px(760.)));
    cx.simulate_accessibility_activation();
    for label in [
        "Wi-Fi",
        "Materials",
        "Tinted",
        "Motion",
        "Merge",
        "Settings",
        "Reduce transparency",
        "Done",
        "Controls",
    ] {
        activate(cx, label);
    }
    cx.update(|_, cx| {
        let app = root.read(cx);
        assert!(!app.toggles[2]);
        assert_eq!(app.page, 0);
        assert_eq!(app.variant, 2);
        assert!(app.merged && app.preferences.reduce_transparency);
    });
}

struct Probe {
    color: u32,
    transparent: bool,
}
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        GlassScene::new()
            .settings(GlassSettings {
                reduce_transparency: !self.transparent,
                ..Default::default()
            })
            .child(
                div().size_full().bg(rgb(0xff0000)).child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(96.))
                        .h_full()
                        .w(px(144.))
                        .bg(rgb(self.color)),
                ),
            )
            .child(
                div().absolute().left(px(40.)).top(px(20.)).child(
                    GlassSurface::new("test-glass")
                        .glass(
                            Glass::clear()
                                .magnification(2.)
                                .refraction(0.)
                                .blur(0.)
                                .shine(0.),
                        )
                        .w(px(160.))
                        .h(px(120.))
                        .child(
                            div()
                                .absolute()
                                .left(px(75.))
                                .top(px(55.))
                                .size(px(10.))
                                .bg(rgb(0x00ff00)),
                        ),
                ),
            )
    }
}

#[test]
#[ignore = "requires a headless GPU renderer"]
fn live_backdrop_tracks_content_and_excludes_the_foreground() {
    let mut cx = HeadlessAppContext::with_platform(
        maui_platform::current_text_system(),
        Arc::new(()),
        maui_platform::current_headless_renderer,
    );
    let window = cx
        .open_window(size(px(240.), px(160.)), |_, cx| {
            cx.new(|_| Probe {
                color: 0x0000ff,
                transparent: true,
            })
        })
        .unwrap();
    let handle = window.into();
    let mut render = |color, transparent| {
        window
            .update(&mut cx, |s, _, cx| {
                s.color = color;
                s.transparent = transparent;
                cx.notify()
            })
            .unwrap();
        cx.update_window(handle, |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
        let image = cx.capture_screenshot(handle).unwrap();
        let sz = image.size();
        let pixel = |x: usize| {
            image.pixels()
                [(sz.height.0 as usize / 2) * sz.width.0 as usize + x * sz.width.0 as usize / 240]
        };
        [pixel(15), pixel(84), pixel(120)]
    };
    let [outside, inside, above] = render(0x0000ff, true);
    assert!(outside[2] > 230 && outside[0] < 24, "outside {outside:?}");
    assert!(
        above[1] > 230 && above[0] < 24 && above[2] < 24,
        "foreground {above:?}"
    );
    assert!(
        inside[0] > 210 && inside[2] < 64,
        "refracted blue {inside:?}"
    );
    let changed = render(0x00ff00, true)[1];
    assert!(
        changed[1] > 210 && changed[2] < 64,
        "refracted green {changed:?}"
    );
    assert_eq!(render(0x00ff00, false)[1], render(0x0000ff, false)[1]);
}

#[test]
#[ignore = "requires a headless GPU renderer"]
fn sidebar_paints_a_single_moving_highlight_after_idle() {
    struct Sidebar(usize);
    impl Render for Sidebar {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            GlassScene::new()
                .theme(GlassTheme {
                    selected: rgb(0xff0000),
                    ..Default::default()
                })
                .child(
                    GlassSidebar::new(
                        "topics",
                        "Topics",
                        ["One", "Two", "Three", "Four"],
                        self.0,
                        |_, _, _| {},
                    )
                    .w_full(),
                )
        }
    }
    let mut cx = HeadlessAppContext::with_platform(
        maui_platform::current_text_system(),
        Arc::new(()),
        maui_platform::current_headless_renderer,
    );
    let view = cx
        .open_window(size(px(200.), px(240.)), |_, cx| cx.new(|_| Sidebar(0)))
        .unwrap();
    let handle = view.into();
    let mut highlight = |ms, index| {
        cx.advance_clock(std::time::Duration::from_millis(ms));
        view.update(&mut cx, |s, _, cx| {
            s.0 = index;
            cx.notify()
        })
        .unwrap();
        cx.update_window(handle, |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        let frame = cx.capture_screenshot(handle).unwrap();
        let width = frame.size().width.0 as usize;
        let mut rows = frame
            .pixels()
            .chunks_exact(width)
            .enumerate()
            .filter_map(|(y, row)| {
                let [b, g, r, _] = row[width * 3 / 4];
                (r > 220 && g < 50 && b < 50).then_some(y)
            });
        let first = rows.next().expect("missing highlight");
        for (expected, y) in (first + 1..).zip(rows) {
            assert_eq!(expected, y, "more than one highlight");
        }
        first
    };
    let start = highlight(0, 0);
    assert_eq!(highlight(3000, 3), start);
    let middle = highlight(70, 3);
    let end = highlight(1000, 3);
    assert!(start < middle && middle < end, "{start}, {middle}, {end}");
}

fn library(topic: usize) -> AppView {
    let mut app = AppView {
        page: 3,
        preferences: GlassSettings {
            reduce_motion: true,
            ..Default::default()
        },
        ..Default::default()
    };
    app.catalog.topic = topic;
    app
}

fn bounds(cx: &mut VisualTestContext, label: &str) -> maui::accesskit::Rect {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let node = w
            .last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap_or_else(|| panic!("missing {label}"));
        node.1.bounds().unwrap()
    })
}

#[maui::test]
fn library_navigation_stays_in_place_across_topics_and_scrolling(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| library(0));
    cx.simulate_resize(size(px(920.), px(820.)));
    cx.simulate_accessibility_activation();
    let sidebar = catalog::TOPICS.map(|label| bounds(cx, label));
    let bottom = bounds(cx, "Library");
    assert!(sidebar[0].y0 > bounds(cx, "Settings").y1 + 30.);
    for label in catalog::TOPICS
        .into_iter()
        .cycle()
        .skip(1)
        .take(catalog::TOPICS.len())
    {
        activate(cx, label);
        assert_eq!(
            sidebar,
            catalog::TOPICS.map(|label| bounds(cx, label)),
            "{label}"
        );
        assert_eq!(bounds(cx, "Library"), bottom);
    }

    for (width, navigation, x) in [(920., "Forms", 480.), (360., "Components", 140.)] {
        cx.simulate_resize(size(px(width), px(520.)));
        let before = bounds(cx, navigation);
        let field = bounds(cx, "Pin to favorites");
        cx.simulate_event(maui::ScrollEvent {
            position: maui::point(px(x), px(238.)),
            delta: maui::ScrollDelta::Pixels(maui::point(px(0.), px(-90.))),
            ..Default::default()
        });
        assert!(
            bounds(cx, "Pin to favorites").y0 < field.y0,
            "width {width}"
        );
        assert_eq!(bounds(cx, navigation), before);
        if width < 400. {
            activate(cx, "Components");
        }
        activate(cx, "Choices");
        assert_eq!(bounds(cx, navigation), before);
        if width < 400. {
            activate(cx, "Components");
        }
        activate(cx, "Forms");
        assert_eq!(bounds(cx, "Pin to favorites"), field);
    }
}

#[maui::test]
fn resizing_a_short_sidebar_keeps_the_selected_row_visible(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| library(6));
    cx.simulate_resize(size(px(920.), px(820.)));
    cx.simulate_accessibility_activation();
    let row = bounds(cx, "Collections");
    cx.simulate_resize(size(px(667.), px(375.)));
    let item = bounds(cx, "Collections");
    assert_eq!(item.height(), row.height());
    assert!(item.y1 < bounds(cx, "Library").y0, "{item:?}");
}

#[maui::test]
fn library_forms_and_keyboard_navigation(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| library(0));
    cx.simulate_resize(size(px(920.), px(820.)));
    cx.simulate_accessibility_activation();
    for label in [
        "Pin to favorites",
        "Increase Copies",
        "Choices",
        "Dark",
        "Quality",
    ] {
        activate(cx, label);
    }
    cx.simulate_keystrokes("end enter");
    cx.run_until_parked();
    activate(cx, "Purple");
    cx.update(|_, cx| {
        let state = &root.read(cx).catalog;
        assert!(state.saved);
        assert_eq!(state.count, 4.);
        assert_eq!(state.mode, 1);
        assert_eq!(state.rating, 2);
        assert_eq!(state.tint, rgb(0xa25af9));
    });
    activate(cx, "Custom color");
    let channel = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Opacity") && n.role() == maui::Role::Slider)
            .expect("opacity slider")
            .0
    });
    cx.simulate_accessibility_action(
        channel,
        Action::SetValue,
        Some(maui::accesskit::ActionData::NumericValue(128.)),
    );
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).catalog.tint, rgba(0xa25af980)));
}
#[maui::test]
fn narrow_library_navigates_and_dismisses_transient_panels(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| library(0));
    cx.simulate_resize(size(px(360.), px(800.)));
    cx.simulate_accessibility_activation();
    for label in [
        "Components",
        "Navigation",
        "Next page",
        "Itinerary",
        "Back",
        "Trip details",
        "Components",
        "Presentations",
        "Actions",
        "Save a copy",
        "Open sheet",
        "Done",
        "Show dialog",
        "Close",
        "Reset selection",
        "Cancel",
    ] {
        activate(cx, label);
    }
    cx.update(|_, cx| {
        let state = &root.read(cx).catalog;
        assert_eq!(state.topic, 4);
        assert_eq!(state.page, 1);
        assert!(state.expanded);
        assert_eq!(state.status, 1);
    });
    activate(cx, "Reset selection");
    activate(cx, "Reset");
    cx.update(|_, cx| assert_eq!(root.read(cx).catalog.status, 3));
}
#[maui::test]
fn sorting_and_tile_selection_use_the_same_album(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| library(6));
    cx.simulate_resize(size(px(360.), px(820.)));
    cx.simulate_accessibility_activation();
    for label in ["Forest", "Album", "Photos", "Photos"] {
        activate(cx, label);
    }
    cx.update(|_, cx| {
        let s = &root.read(cx).catalog;
        assert_eq!(s.album, 2);
        assert_eq!(
            s.order,
            GlassSort {
                column: 1,
                ascending: false
            }
        );
    });
    let first = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.row_index() == Some(1) && n.column_index() == Some(0))
            .expect("first album")
            .0
    });
    cx.simulate_accessibility_action(first, Action::Click, None);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).catalog.album, 1));
}

#[maui::test]
fn calendar_browsing_and_period_changes_keep_independent_values(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| library(2));
    cx.simulate_resize(size(px(920.), px(910.)));
    cx.simulate_accessibility_activation();
    let time = bounds(cx, "Time hour");
    // April 2028 spans six weeks while February spans five.
    for month in [
        "Next month",
        "Next month",
        "Previous month",
        "Previous month",
    ] {
        activate(cx, month);
        assert_eq!(bounds(cx, "Time hour"), time);
    }
    for label in [
        "2028-02-29",
        "12-hour clock",
        "Time period",
        "PM",
        "Time minute",
        "35",
    ] {
        activate(cx, label);
    }
    cx.update(|_, cx| {
        let state = &root.read(cx).catalog;
        assert_eq!(state.date, Date::new(2028, 2, 29).unwrap());
        assert_eq!(state.time, Time::new(21, 35, 0, 0).unwrap());
    });
}
#[test]
#[ignore = "requires a headless GPU renderer"]
fn render_component_library_at_phone_and_desktop_widths() {
    let mut cx = HeadlessAppContext::with_platform(
        maui_platform::current_text_system(),
        Arc::new(()),
        maui_platform::current_headless_renderer,
    );
    for width in [360, 920] {
        let view = cx
            .open_window(size(px(width as f32), px(820.)), |_, cx| {
                cx.new(|_| library(0))
            })
            .unwrap();
        let handle = view.into();
        let mut last = None;
        for topic in 0..catalog::TOPICS.len() {
            view.update(&mut cx, |s, _, cx| {
                s.catalog.topic = topic;
                cx.notify()
            })
            .unwrap();
            cx.update_window(handle, |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
            cx.run_until_parked();
            let shot = cx.capture_screenshot(handle).unwrap();
            if let Some(before) = last {
                let prev: Vec<[u8; 4]> = before;
                assert!(
                    shot.pixels()
                        .iter()
                        .zip(&prev)
                        .filter(|(a, b)| a != b)
                        .count()
                        > 1000,
                    "topic {topic}"
                );
            }
            if let Some(dir) = std::env::var_os("LIQUID_UI_CAPTURE_DIR") {
                let file =
                    std::path::PathBuf::from(dir).join(format!("library-{width}-{topic}.png"));
                let mut pixels = shot.as_bytes().to_vec();
                for pixel in pixels.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
                image::save_buffer(
                    file,
                    &pixels,
                    shot.size().width.0 as u32,
                    shot.size().height.0 as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
            }
            last = Some(shot.pixels().to_vec());
        }
    }
}
