use maui::{prelude::*, px, rgb, svg};

#[derive(Clone, Copy)]
pub enum Symbol {
    Settings,
    Close,
    Airplane,
    Cellular,
    Wifi,
    Bluetooth,
    Moon,
    Light,
    Torch,
    Lock,
    Open,
    Sound,
    SoundOff,
    Weather,
    Controls,
    Layers,
    Motion,
    Spark,
    Arrow,
    Form,
    Choices,
    Calendar,
    Navigation,
    Panels,
    Feedback,
    Collection,
}

pub fn glyph(symbol: Symbol, size: f32, color: u32) -> impl IntoElement {
    use Symbol::*;
    let data = match symbol {
        Settings => {
            r#"<path d="M3 7h4m5 0h9M3 17h9m5 0h4"/><circle cx="9" cy="7" r="2.6"/><circle cx="15" cy="17" r="2.6"/>"#
        }
        Close => r#"<path d="M6 6l12 12M18 6 6 18"/>"#,
        Airplane => {
            r#"<path fill="black" stroke-width=".8" d="m2 8 2.2.3 2.5 2.5 4.6-.5-4-8.4 2.8.2 6.4 8c7.8-.8 7.8 4.6 0 3.8l-6.4 8-2.8.2 4-8.4-4.6-.5-2.5 2.5-2.2.3 1.4-4z"/>"#
        }
        Cellular => {
            r#"<path d="M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14M8 8a6 6 0 0 0 0 8M16 8a6 6 0 0 1 0 8M12 12v9"/><circle fill="black" cx="12" cy="12" r="1.5"/>"#
        }
        Wifi => {
            r#"<path stroke-width="2.7" d="M2 8a15 15 0 0 1 20 0M5.5 12a9.6 9.6 0 0 1 13 0M9 16a4.4 4.4 0 0 1 6 0"/><circle fill="black" cx="12" cy="19" r=".8"/>"#
        }
        Bluetooth => r#"<path d="m6 6 12 11-6 5V2l6 5L6 18"/>"#,
        Moon => {
            r#"<path fill="black" stroke-width="1" d="M20.9 15A9.6 9.6 0 0 1 9 3.1a9.3 9.3 0 1 0 11.9 11.9z"/>"#
        }
        Light => {
            r#"<circle fill="black" cx="12" cy="12" r="4.8"/><path d="M12 1v2m0 18v2M1 12h2m18 0h2M4 4l1.6 1.6M18.4 18.4 20 20M4 20l1.6-1.6M18.4 5.6 20 4"/>"#
        }
        Torch => {
            r#"<path fill="black" stroke="none" fill-rule="evenodd" d="M6 2h12v2H6zM6 5h12l-2.6 5v10a2 2 0 0 1-2 2h-2.8a2 2 0 0 1-2-2V10zM10.5 12a1.5 1.5 0 0 1 3 0v2a1.5 1.5 0 0 1-3 0z"/>"#
        }
        Lock => {
            r#"<rect x="5" y="10" width="14" height="11" rx="3" fill="black"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>"#
        }
        Open => {
            r#"<rect x="5" y="10" width="14" height="11" rx="3" fill="black"/><path d="M8 10V7a4 4 0 0 1 8 0"/>"#
        }
        Sound => {
            r#"<path fill="black" d="M2 9h4l5-4v14l-5-4H2z"/><path d="M15 9a4 4 0 0 1 0 6M18 6a8 8 0 0 1 0 12M21 3a13 13 0 0 1 0 18"/>"#
        }
        SoundOff => {
            r#"<path fill="black" d="M2 9h4l5-4v14l-5-4H2z"/><path d="m16 9 6 6m-6 0 6-6"/>"#
        }
        Weather => {
            r#"<path fill="black" d="M6 20a4 4 0 1 1 .4-8A6 6 0 0 1 18 13a3.5 3.5 0 1 1 0 7z"/>"#
        }
        Controls => {
            r#"<rect x="3" y="4" width="18" height="6" rx="3"/><rect x="3" y="14" width="18" height="6" rx="3"/><circle fill="black" cx="7" cy="7" r=".65"/><circle fill="black" cx="17" cy="17" r=".65"/>"#
        }
        Layers => r#"<path d="m12 2 10 5-10 5L2 7zM2 12l10 5 10-5M2 17l10 5 10-5"/>"#,
        Motion => r#"<circle cx="8" cy="12" r="6"/><circle cx="16" cy="12" r="6"/>"#,
        Spark => {
            r#"<path fill="black" d="M10 4c-1 7-2 8-8 9 6 1 7 2 8 9 1-7 2-8 8-9-6-1-7-2-8-9M19 2v6m-3-3h6"/>"#
        }
        Arrow => r#"<path d="M3 12h18M7 8l-4 4 4 4M17 8l4 4-4 4"/>"#,
        Form => {
            r#"<rect x="3" y="3" width="18" height="18" rx="4"/><path d="M7 8h10M7 12h10M7 16h5"/>"#
        }
        Choices => r#"<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>"#,
        Calendar => {
            r#"<rect x="3" y="5" width="18" height="16" rx="3"/><path d="M3 10h18M8 3v4m8-4v4M8 15h2m4 0h2"/>"#
        }
        Navigation => r#"<path d="M3 11 21 3l-8 18-2-8-8-2Z"/>"#,
        Panels => {
            r#"<rect x="3" y="3" width="18" height="18" rx="4"/><path d="M3 12h18m-11 4h4"/>"#
        }
        Feedback => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v6m0 4v-.3"/>"#,
        Collection => {
            r#"<rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/>"#
        }
    };
    let svg_data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{data}</svg>"#
    );
    svg()
        .data(svg_data.as_bytes())
        .size(px(size))
        .text_color(rgb(color))
        .flex_none()
}
