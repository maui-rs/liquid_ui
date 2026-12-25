use super::*;
use maui::{AnyElement, App, Rgba};

pub(super) const TOPICS: [&str; 7] = [
    "Forms",
    "Choices",
    "Date & time",
    "Navigation",
    "Presentations",
    "Feedback",
    "Collections",
];
const ALBUMS: [(&str, usize); 6] = [
    ("Sunrise", 24),
    ("Tahoe", 83),
    ("Forest", 16),
    ("Wildlife", 45),
    ("Sierra", 62),
    ("Trails", 31),
];
const COLORS: [(&str, u32); 6] = [
    ("Blue", 0x147afb),
    ("Purple", 0xa25af9),
    ("Rose", 0xf44278),
    ("Orange", 0xff9123),
    ("Green", 0x1bc674),
    ("Teal", 0x26bbcf),
];

pub(super) struct Catalog {
    pub(super) topic: usize,
    pub(super) fields: [String; 3],
    pub(super) saved: bool,
    pub(super) count: f64,
    pub(super) interval: [f64; 2],
    pub(super) mode: usize,
    choice: Selection,
    pub(super) tint: Rgba,
    pub(super) edit_color: bool,
    pub(super) date: Date,
    pub(super) time: Time,
    pub(super) twelve: bool,
    pub(super) page: usize,
    pub(super) expanded: bool,
    pub(super) rating: usize,
    pub(super) status: usize,
    pub(super) order: GlassSort,
    pub(super) album: usize,
}
impl Default for Catalog {
    fn default() -> Self {
        Self {
            topic: 0,
            fields: Default::default(),
            saved: false,
            count: 3.,
            interval: [20., 70.],
            mode: 0,
            choice: Selection::Multiple([0, 2].into_iter().collect()),
            tint: rgb(COLORS[0].1),
            edit_color: false,
            date: Date::new(2028, 2, 18).unwrap(),
            time: Time::new(9, 30, 0, 0).unwrap(),
            twelve: false,
            page: 0,
            expanded: false,
            rating: 0,
            status: 0,
            order: GlassSort {
                column: 1,
                ascending: false,
            },
            album: 1,
        }
    }
}
fn change<T: 'static>(
    cx: &Context<AppView>,
    field: impl Fn(&mut Catalog) -> &mut T + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    cx.processor(move |app, v, _, cx| {
        *field(&mut app.catalog) = v;
        cx.notify()
    })
}
fn edit(cx: &Context<AppView>, i: usize) -> impl Fn(String, &mut App) + 'static {
    let app = cx.weak_entity();
    move |v, cx| {
        let _ = app.update(cx, |app, cx| {
            app.catalog.fields[i] = v;
            cx.notify()
        });
    }
}
impl Catalog {
    pub(super) fn view(&self, cx: &Context<AppView>) -> AnyElement {
        let content = match self.topic {
            0 => self.forms(cx),
            1 => self.choices(cx),
            2 => self.dates(cx),
            3 => self.navigation(cx),
            4 => self.panels(cx),
            5 => self.feedback(cx),
            _ => self.collections(cx),
        };
        GlassSplitView::new(
            "topics",
            "Components",
            TOPICS,
            self.topic,
            content,
            change(cx, |s| &mut s.topic),
        )
        .max_w(px(824.))
        .sidebar_width(208.)
        .min_detail_width(340.)
        .icons(
            [
                Form, Choices, Calendar, Navigation, Panels, Feedback, Collection,
            ]
            .map(|icon| glyph(icon, 19., WHITE)),
        )
        .into_any_element()
    }

    fn collections(&self, cx: &Context<AppView>) -> AnyElement {
        let mut rows = [0, 1, 2, 3, 4, 5];
        if self.order.column == 0 {
            rows.sort_by_key(|&i| ALBUMS[i].0);
        } else {
            rows.sort_by_key(|&i| ALBUMS[i].1);
        }
        if !self.order.ascending {
            rows.reverse();
        }
        let album = self.album;
        let select = std::rc::Rc::new(change(cx, |s| &mut s.album));
        let table = GlassTable::new(
            "albums",
            "Albums",
            [
                GlassColumn::new("Album", 116.).flexible().sortable(),
                GlassColumn::new("Photos", 110.).numeric().sortable(),
            ],
            rows.len(),
            move |r, c, _, _| {
                let (name, count) = ALBUMS[rows[r]];
                if c == 0 {
                    name.to_owned()
                } else {
                    count.to_string()
                }
            },
        )
        .glass(Glass::identity())
        .row_key(move |r| rows[r].into())
        .sort(Some(self.order), change(cx, |s| &mut s.order))
        .selection(
            Selection::Single(rows.iter().position(|&i| i == album)),
            cx.processor(move |s, selection, _, cx| {
                if let Selection::Single(Some(r)) = selection {
                    s.catalog.album = rows[r];
                    cx.notify()
                }
            }),
        );
        let tiles = GlassGrid::new(
            "tiles",
            "Choose an album",
            ALBUMS.len(),
            2,
            move |i, _, _| {
                let choose = select.clone();
                GlassButton::new("album", ALBUMS[i].0, move |_, w, cx| choose(i, w, cx))
                    .selected(i == album)
                    .w_full()
                    .h_full()
            },
        )
        .tile_height(46.)
        .h(px(162.));
        GlassList::new(
            "collection",
            format!("{} photos in {}", ALBUMS[album].1, ALBUMS[album].0),
        )
        .form()
        .child(table.h(px(308.)))
        .child(tiles)
        .into_any_element()
    }

    fn forms(&self, cx: &Context<AppView>) -> AnyElement {
        GlassList::new("fields", "Text & values")
            .form()
            .child(
                GlassAutocomplete::new(
                    "search",
                    "Search albums",
                    self.fields[0].clone(),
                    ALBUMS.map(|a| a.0),
                    edit(cx, 0),
                )
                .on_select(change(cx, |s| &mut s.album))
                .on_submit(|_, w, cx| GlassNotice::new("Search submitted").show(w, cx).detach()),
            )
            .child(
                GlassTextField::new("password", "Password", self.fields[1].clone(), edit(cx, 1))
                    .secure()
                    .placeholder("Example password"),
            )
            .child(
                GlassTextField::new("note", "Note", self.fields[2].clone(), edit(cx, 2))
                    .multiline(3)
                    .placeholder("Add a note")
                    .max_length(160),
            )
            .child(GlassCheckbox::new(
                "pin",
                "Pin to favorites",
                self.saved,
                change(cx, |s| &mut s.saved),
            ))
            .child(
                GlassStepper::new("count", "Copies", self.count, change(cx, |s| &mut s.count))
                    .range(1., 10.),
            )
            .child(
                text(
                    format!("Range   {:.0} – {:.0}", self.interval[0], self.interval[1]),
                    14.,
                )
                .px(px(6.)),
            )
            .child(GlassRangeSlider::new(
                "range",
                "Range",
                ValueRange::new(0., 100.).step(5.),
                self.interval,
                change(cx, |s| &mut s.interval),
            ))
            .into_any_element()
    }
    fn choices(&self, cx: &Context<AppView>) -> AnyElement {
        GlassList::new("choices", "Selection")
            .form()
            .child(
                GlassTabs::new(
                    "mode",
                    ["Light", "Dark", "Auto"],
                    self.mode,
                    change(cx, |s| &mut s.mode),
                )
                .segmented()
                .label("Appearance"),
            )
            .child(
                GlassPicker::new(
                    "quality",
                    "Quality",
                    ["Original", "High", "Medium", "Low"],
                    self.rating,
                    change(cx, |s| &mut s.rating),
                )
                .disabled([3]),
            )
            .child(
                GlassChoiceList::new(
                    "views",
                    "Show in sidebar",
                    ["Recents", "Shared", "Favorites"],
                    self.choice.clone(),
                    change(cx, |s| &mut s.choice),
                )
                .minimum_selected(1),
            )
            .child(GlassColorPicker::new(
                "colors",
                "Highlight color",
                COLORS.map(|(s, c)| (s, rgb(c))),
                self.tint,
                change(cx, |s| &mut s.tint),
            ))
            .child(
                GlassDisclosure::new(
                    "custom",
                    "Custom color",
                    self.edit_color,
                    change(cx, |s| &mut s.edit_color),
                )
                .child(GlassColorEditor::new(
                    "rgba",
                    "Color",
                    self.tint,
                    change(cx, |s| &mut s.tint),
                )),
            )
            .child(
                GlassButton::new("tint", "Selected color", |_, w, cx| {
                    GlassNotice::new("Color applied").show(w, cx).detach()
                })
                .glass(Glass::regular().capsule().tint(self.tint)),
            )
            .into_any_element()
    }
    fn dates(&self, cx: &Context<AppView>) -> AnyElement {
        GlassList::new("date-time", "Schedule")
            .form()
            .child(
                GlassDatePicker::new("calendar", "Date", self.date, change(cx, |s| &mut s.date))
                    .monday_first(true),
            )
            .child(
                GlassTimePicker::new("time", "Time", self.time, change(cx, |s| &mut s.time))
                    .minute_interval(5)
                    .twelve_hour(self.twelve),
            )
            .child(
                GlassRow::new("clock", "12-hour clock").trailing(GlassSwitch::new(
                    "period",
                    "12-hour clock",
                    self.twelve,
                    change(cx, |s| &mut s.twelve),
                )),
            )
            .into_any_element()
    }
    fn navigation(&self, cx: &Context<AppView>) -> AnyElement {
        let pages = ["Lake", "Forest", "Summit"];
        GlassList::new("navigation", "Navigation")
            .form()
            .child(
                GlassNavigationBar::new("nav", "Tahoe")
                    .subtitle(pages[self.page])
                    .leading(
                        GlassButton::new(
                            "prev",
                            "Previous page",
                            cx.listener(|s, _, _, cx| {
                                s.catalog.page = (s.catalog.page + 2) % 3;
                                cx.notify()
                            }),
                        )
                        .size(px(44.))
                        .help("Previous page")
                        .child("‹"),
                    )
                    .trailing(
                        GlassButton::new(
                            "next",
                            "Next page",
                            cx.listener(|s, _, _, cx| {
                                s.catalog.page = (s.catalog.page + 1) % 3;
                                cx.notify()
                            }),
                        )
                        .size(px(44.))
                        .help("Next page")
                        .child("›"),
                    ),
            )
            .child(
                GlassPager::new(
                    "pager",
                    "Places",
                    pages,
                    self.page,
                    move |i, _, _| {
                        GlassSurface::new(("place", i))
                            .glass(
                                Glass::clear()
                                    .rounded(23.)
                                    .tint(rgba([0x008be68a, 0x17836698, 0x8057cc88][i])),
                            )
                            .size_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(9.))
                            .child(glyph([Weather, Layers, Spark][i], 34., WHITE))
                            .child(heading(pages[i]))
                    },
                    change(cx, |s| &mut s.page),
                )
                .h(px(184.)),
            )
            .child(
                GlassDisclosure::new(
                    "details",
                    "Trip details",
                    self.expanded,
                    change(cx, |s| &mut s.expanded),
                )
                .child(
                    GlassRow::new("group", "Travelers")
                        .subtitle("Confirmed")
                        .trailing(GlassBadge::new("3")),
                ),
            )
            .child(
                GlassToolbar::new("tools", "Actions")
                    .justify_center()
                    .child(
                        GlassButton::new("save", "Save", |_, w, cx| {
                            GlassNotice::new("Saved").show(w, cx).detach()
                        })
                        .button_style(GlassButtonStyle::Plain),
                    )
                    .child(
                        GlassButton::new("route", "Itinerary", |_, w, cx| {
                            GlassPage::new("itinerary", "Itinerary")
                                .push(w, cx, |_: Response<()>, _, _| {
                                    GlassList::new("schedule", "Lake Tahoe")
                                        .child(
                                            GlassRow::new("walk", "Lakeside walk")
                                                .subtitle("09:30"),
                                        )
                                        .child(GlassRow::new("lunch", "Picnic").subtitle("12:00"))
                                        .child(
                                            GlassRow::new("hike", "Summit trail").subtitle("14:00"),
                                        )
                                        .p(px(18.))
                                })
                                .detach()
                        })
                        .button_style(GlassButtonStyle::Plain),
                    ),
            )
            .into_any_element()
    }
    fn panels(&self, cx: &Context<AppView>) -> AnyElement {
        let set = cx.weak_entity();
        let clear = cx.weak_entity();
        let confirm = cx.weak_entity();
        GlassList::new("panels", "Menus & panels")
            .form()
            .child(
                GlassMenu::new("actions", "Actions")
                    .item(GlassMenuItem::new("Save a copy", move |_, cx| {
                        let _ = set.update(cx, |s, cx| {
                            s.catalog.status = 1;
                            cx.notify()
                        });
                    }))
                    .item(GlassMenuItem::new("Print", |_, _| {}).disabled(true))
                    .item(
                        GlassMenuItem::new("Remove", move |_, cx| {
                            let _ = clear.update(cx, |s, cx| {
                                s.catalog.status = 2;
                                cx.notify()
                            });
                        })
                        .destructive(),
                    ),
            )
            .child(
                GlassButton::new("sheet", "Open sheet", |_, w, cx| {
                    GlassPanel::sheet("appearance", "Display options")
                        .detents([0.42, 0.8])
                        .show(w, cx, |done, w, _| {
                            let text = if w.system_preferences().reduce_transparency {
                                "Reduced transparency"
                            } else {
                                "System transparency"
                            };
                            column().gap(px(16.)).child(text).child(
                                GlassButton::new("done", "Done", move |_, w, _| {
                                    done.finish((), w);
                                })
                                .prominent(),
                            )
                        })
                        .detach();
                })
                .prominent(),
            )
            .child(GlassButton::new("info", "Show popover", |event, w, cx| {
                GlassPanel::popover("pop", "Location", event.position())
                    .show(w, cx, |_: Response<()>, _, _| {
                        text("Lake Tahoe, Sierra Nevada", 16.)
                    })
                    .detach();
            }))
            .child(GlassButton::new("dialog", "Show dialog", |_, w, cx| {
                GlassPanel::dialog("info", "About this example")
                    .show(w, cx, |_: Response<()>, _, _| {
                        text(
                            "Use Escape or the close button to return to the gallery.",
                            16.,
                        )
                    })
                    .detach();
            }))
            .child(
                GlassButton::new("confirm", "Reset selection", move |_, w, cx| {
                    let root = confirm.clone();
                    GlassPanel::alert("reset", "Reset selection?")
                        .confirm(
                            w,
                            cx,
                            "Your choices will return to their defaults.",
                            "Cancel",
                            "Reset",
                            move |_, cx| {
                                let _ = root.update(cx, |s, cx| {
                                    s.catalog = Catalog {
                                        topic: 4,
                                        status: 3,
                                        ..Default::default()
                                    };
                                    cx.notify()
                                });
                            },
                        )
                        .detach();
                })
                .destructive(),
            )
            .footer(
                [
                    "Choose an action to try it.",
                    "Copy saved.",
                    "Copy removed.",
                    "Defaults restored.",
                ][self.status],
            )
            .into_any_element()
    }
    fn feedback(&self, cx: &Context<AppView>) -> AnyElement {
        GlassList::new("feedback", "Status & progress")
            .form()
            .child(GlassRow::new("updates", "Notifications").trailing(GlassBadge::new("5")))
            .child(GlassProgress::new(
                "progress",
                "Transfer",
                self.count as f32 / 10.,
            ))
            .child(
                GlassStepper::new("files", "Files", self.count, change(cx, |s| &mut s.count))
                    .range(1., 10.),
            )
            .child(
                row()
                    .gap(px(14.))
                    .child(
                        GlassGauge::new("storage", "Storage", self.count)
                            .range(0., 10.)
                            .diameter(88.)
                            .value_label(format!("{:.0}%", self.count * 10.)),
                    )
                    .child(div().min_w_0().flex_1().child(GlassProgress::indeterminate(
                        "spinner",
                        "Checking for updates",
                    ))),
            )
            .child(
                GlassEmptyState::new("empty", "No downloads", "Finished files will appear here.")
                    .icon(glyph(Layers, 36., WHITE))
                    .action(
                        GlassButton::new("notify", "Show notice", |_, w, cx| {
                            GlassNotice::new("All files are up to date")
                                .show(w, cx)
                                .detach()
                        })
                        .prominent(),
                    ),
            )
            .into_any_element()
    }
}
