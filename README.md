# Liquid UI

English · [简体中文](https://github.com/maui-rs/liquid_ui/blob/main/README-ZH.md)

Liquid UI brings refractive glass surfaces, controls, and spring-driven transitions to [MAUI](https://github.com/maui-rs/maui).

## Getting started

Run this command in your MAUI project directory.

```sh
maui add liquid_ui
```

Add a control in a MAUI view.

```rust
use liquid_ui::{Glass, GlassButton};
use maui::{IntoElement, Styled, px, rgba};

fn action() -> impl IntoElement {
    GlassButton::new("save", "Save", |_, _, _| println!("Save"))
        .glass(Glass::regular().capsule().tint(rgba(0x087cffe0)))
        .w(px(110.))
}
```

## Components

| Task | Components | Features |
| --- | --- | --- |
| Actions | `GlassButton`, `GlassSwitch`, `GlassCheckbox` | Standard, prominent and destructive buttons, icon help, switches and mixed checkboxes. |
| Text | `GlassTextField`, `GlassAutocomplete` | Search, password and multiline editing, validation, clearing and suggestions. |
| Values | `GlassSlider`, `GlassRangeSlider`, `GlassStepper` | Horizontal and vertical tracks, two-thumb selection, steps and value formatting. |
| Selection | `GlassPicker`, `GlassChoiceList`, `GlassTabs` | Dropdowns, single and multiple choice, segmented controls and tabs. |
| Date and time | `GlassDatePicker`, `GlassTimePicker` | Date limits, selectable days, first weekday, 12- or 24-hour time and minute intervals. |
| Color | `GlassColorPicker`, `GlassColorEditor` | Named swatches and RGB channels with optional opacity editing. |
| Groups | `GlassList`, `GlassRow`, `GlassDisclosure` | Grouped lists, forms, leading and trailing content and collapsible sections. |
| Large collections | `GlassGrid`, `GlassTable` | Lazy tiles and cells, two-axis table scrolling, sort requests and row selection. |
| Navigation | `GlassNavigationBar`, `GlassToolbar`, `GlassPage` | Navigation bars, grouped commands and detail pages that can return a value. |
| Layout and paging | `GlassSidebar`, `GlassSplitView`, `GlassPager` | A sidebar that folds into a picker at compact widths and swipeable pages. |
| Menus and panels | `GlassMenu`, `GlassPanel` | Commands, dialogs, confirmations, anchored popovers and draggable sheets. |
| Feedback | `GlassProgress`, `GlassGauge`, `GlassBadge`, `GlassNotice`, `GlassEmptyState` | Progress bars, spinners, meters, badges, queued notices and empty states. |

Keep the current value in your view. Update it in the change callback and call `cx.notify()`. Give controls stable IDs that are unique among siblings to preserve focus and animation state. Supply a meaningful label for icon buttons so screen readers can announce their action.

## Glass and motion

Place any MAUI content in a `GlassSurface`. Use `.interactive(true)` for a highlight that follows the pointer. Nearby `GlassShape` elements blend inside a `GlassContainer`. Choose a `GlassTransition` to match geometry, scale in place or switch immediately. Scope a `GlassTheme` and `GlassSettings` to a subtree with `GlassScene`.

Start with `Glass::regular()` for text or `Glass::clear()` over artwork. Use `Glass::identity()` to keep just the content. Adjust tint, edge refraction, magnification, dispersion and highlights. Lengths are in logical pixels.

Backdrop refraction requires Metal or WGPU. System preferences for reduced motion, reduced transparency and high contrast take priority.

## Gallery

Try the controls on the Library page of the [official gallery](https://maui.rs/examples#liquid_ui).
