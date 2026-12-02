use std::{rc::Rc, sync::LazyLock};

use gpui_icons_core::{ColorIcon, Icon, IconRecord, SetCatalog, icon_providers, register};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const ICON_SIZES: [f32; 6] = [16., 20., 24., 28., 32., 40.];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Density {
    Compact,
    Comfortable,
    Spacious,
}

impl Density {
    const ALL: [Self; 3] = [Self::Compact, Self::Comfortable, Self::Spacious];

    fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Comfortable => "Comfortable",
            Self::Spacious => "Spacious",
        }
    }

    fn columns(self) -> usize {
        match self {
            Self::Compact => 8,
            Self::Comfortable => 6,
            Self::Spacious => 4,
        }
    }

    fn row_height(self) -> f32 {
        match self {
            Self::Compact => 84.,
            Self::Comfortable => 104.,
            Self::Spacious => 132.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IconColor {
    Auto,
    Accent,
    Primary,
    Success,
    Warning,
    Danger,
}

impl IconColor {
    const SWATCHES: [Self; 5] = [
        Self::Accent,
        Self::Primary,
        Self::Success,
        Self::Warning,
        Self::Danger,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Accent => "accent",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);

            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("GPUI Icons".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(80.), px(80.)),
                    size(px(1200.), px(860.)),
                ))),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Preview::new(window, cx))
            })
            .expect("failed to open the preview window");
        });
}

fn catalog_sets() -> Vec<SetCatalog> {
    static REGISTERED: LazyLock<()> = LazyLock::new(|| {
        let _ = register(&gpui_icons_remix::PROVIDER);
        let _ = register(&gpui_icons_phosphor::PROVIDER);
        let _ = register(&gpui_icons_lucide::PROVIDER);
        let _ = register(&gpui_icons_kubai::PROVIDER);
        let _ = register(&gpui_icons_kubai_duotone::PROVIDER);
        let _ = register(&gpui_icons_kubai_layered::PROVIDER);
    });
    let _ = &*REGISTERED;

    icon_providers()
        .into_iter()
        .map(|provider| SetCatalog::new(provider.descriptor(), provider.catalog()))
        .collect()
}

struct Preview {
    input: Entity<InputState>,
    sets: Vec<SetCatalog>,
    active_set: Option<&'static str>,
    filtered: Rc<Vec<&'static IconRecord>>,
    scroll: UniformListScrollHandle,
    icon_size: f32,
    density: Density,
    icon_color: IconColor,
    _subscription: Subscription,
}

impl Preview {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search icons"));
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.refilter(cx);
            }
        });

        let focus = input.focus_handle(cx);
        window.focus(&focus, cx);

        let sets = catalog_sets();

        Self {
            input,
            filtered: Rc::new(filter_records(&sets, "", None)),
            sets,
            active_set: None,
            scroll: UniformListScrollHandle::new(),
            icon_size: 24.,
            density: Density::Comfortable,
            icon_color: IconColor::Auto,
            _subscription: subscription,
        }
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().to_string();
        self.filtered = Rc::new(filter_records(&self.sets, &query, self.active_set));
        self.scroll.scroll_to_item_strict(0, ScrollStrategy::Top);
        cx.notify();
    }
}

impl Render for Preview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let total: usize = self.sets.iter().map(|set| set.icons.len()).sum();
        let shown = self.filtered.len();
        let columns = self.density.columns();
        let rows = shown.div_ceil(columns);

        let background = cx.theme().background;
        let foreground = cx.theme().foreground;
        let muted = cx.theme().muted_foreground;
        let border = cx.theme().border;
        let accent = cx.theme().accent;
        let primary = cx.theme().primary;
        let success = cx.theme().success;
        let warning = cx.theme().warning;
        let danger = cx.theme().danger;

        let icon_color = match self.icon_color {
            IconColor::Auto => foreground,
            IconColor::Accent => accent,
            IconColor::Primary => primary,
            IconColor::Success => success,
            IconColor::Warning => warning,
            IconColor::Danger => danger,
        };
        let icon_size = self.icon_size;
        let row_height = self.density.row_height();
        let density = self.density;

        let filtered = Rc::clone(&self.filtered);
        let scroll = self.scroll.clone();
        let active_set = self.active_set;

        let mut set_chips = Vec::with_capacity(self.sets.len() + 1);
        set_chips.push(choice_chip(
            "set-all".into(),
            format!("All {total}"),
            active_set.is_none(),
            cx,
            move |this, cx| {
                this.active_set = None;
                this.refilter(cx);
            },
        ));
        for set in &self.sets {
            let id = set.descriptor.id;
            set_chips.push(choice_chip(
                format!("set-{id}").into(),
                format!("{} {}", set.descriptor.name, set.icons.len()),
                active_set == Some(id),
                cx,
                move |this, cx| {
                    this.active_set = Some(id);
                    this.refilter(cx);
                },
            ));
        }

        let mut size_chips = Vec::with_capacity(ICON_SIZES.len());
        for size in ICON_SIZES {
            size_chips.push(choice_chip(
                format!("size-{size}").into(),
                format!("{size:.0}"),
                (self.icon_size - size).abs() < 0.01,
                cx,
                move |this, cx| {
                    this.icon_size = size;
                    cx.notify();
                },
            ));
        }

        let mut density_chips = Vec::with_capacity(Density::ALL.len());
        for option in Density::ALL {
            density_chips.push(choice_chip(
                format!("density-{}", option.label()).into(),
                option.label(),
                density == option,
                cx,
                move |this, cx| {
                    this.density = option;
                    this.scroll.scroll_to_item_strict(0, ScrollStrategy::Top);
                    cx.notify();
                },
            ));
        }

        let mut color_chips = Vec::with_capacity(IconColor::SWATCHES.len() + 1);
        color_chips.push(choice_chip(
            "color-auto".into(),
            IconColor::Auto.label(),
            self.icon_color == IconColor::Auto,
            cx,
            |this, cx| {
                this.icon_color = IconColor::Auto;
                cx.notify();
            },
        ));
        for (option, color) in [
            (IconColor::Accent, accent),
            (IconColor::Primary, primary),
            (IconColor::Success, success),
            (IconColor::Warning, warning),
            (IconColor::Danger, danger),
        ] {
            color_chips.push(color_swatch(
                format!("color-{}", option.label()).into(),
                color,
                self.icon_color == option,
                cx,
                move |this, cx| {
                    this.icon_color = option;
                    cx.notify();
                },
            ));
        }

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(background)
            .text_color(foreground)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .pt_4()
                    .pb_2()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("GPUI Icons"),
                    )
                    .child(div().text_sm().text_color(muted).child(format!(
                        "{shown} / {total} icons · {} sets",
                        self.sets.len()
                    )))
                    .child(div().flex_1())
                    .child(Input::new(&self.input).cleanable(true).w(px(360.))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .pb_2()
                    .child(control_group("Size", size_chips, muted))
                    .child(control_group("Density", density_chips, muted))
                    .child(control_group("Color", color_chips, muted)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .pb_2()
                    .border_b_1()
                    .border_color(border)
                    .children(set_chips),
            )
            .child(if rows == 0 {
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(muted)
                    .child("No icons match this search")
                    .into_any_element()
            } else {
                uniform_list("icon-grid", rows, move |range, _window, cx| {
                    let muted = cx.theme().muted_foreground;
                    let hover = cx.theme().accent;

                    range
                        .map(|row| {
                            let mut row_element =
                                div().flex().flex_row().w_full().h(px(row_height)).px_2();

                            for column in 0..columns {
                                let index = row * columns + column;
                                row_element = row_element.child(match filtered.get(index) {
                                    Some(record) => {
                                        icon_cell(record, icon_size, icon_color, muted, hover)
                                    }
                                    None => div().flex_1().into_any_element(),
                                });
                            }

                            row_element
                        })
                        .collect::<Vec<_>>()
                })
                .flex_1()
                .min_h_0()
                .track_scroll(&scroll)
                .into_any_element()
            })
    }
}

fn control_group(label: &'static str, children: Vec<AnyElement>, muted: Hsla) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .child(div().text_xs().text_color(muted).child(label))
        .children(children)
        .into_any_element()
}

fn choice_chip(
    id: SharedString,
    label: impl Into<SharedString>,
    selected: bool,
    cx: &mut Context<Preview>,
    on_click: impl Fn(&mut Preview, &mut Context<Preview>) + 'static,
) -> AnyElement {
    let accent = cx.theme().accent;
    let accent_foreground = cx.theme().accent_foreground;
    let border = cx.theme().border;
    let muted = cx.theme().muted_foreground;
    let foreground = cx.theme().foreground;
    let label: SharedString = label.into();

    div()
        .id(ElementId::Name(id))
        .flex_none()
        .rounded_full()
        .border_1()
        .px_3()
        .py_1()
        .text_xs()
        .when(selected, |style| {
            style
                .bg(accent)
                .border_color(accent)
                .text_color(accent_foreground)
        })
        .when(!selected, |this| {
            this.border_color(border)
                .text_color(muted)
                .hover(move |style| style.bg(border).text_color(foreground))
        })
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .into_any_element()
}

fn color_swatch(
    id: SharedString,
    color: Hsla,
    selected: bool,
    cx: &mut Context<Preview>,
    on_click: impl Fn(&mut Preview, &mut Context<Preview>) + 'static,
) -> AnyElement {
    let border = cx.theme().border;
    let foreground = cx.theme().foreground;

    div()
        .id(ElementId::Name(id))
        .size(px(18.))
        .rounded_full()
        .bg(color)
        .border_2()
        .border_color(if selected { foreground } else { border })
        .hover(move |style| style.border_color(foreground))
        .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
        .into_any_element()
}

fn icon_cell(
    record: &'static IconRecord,
    icon_size: f32,
    icon_color: Hsla,
    muted: Hsla,
    hover: Hsla,
) -> AnyElement {
    let meta = match record.style {
        Some(style) => format!("{} · {style}", record.set),
        None => record.set.to_owned(),
    };

    let icon = if record.colorful {
        ColorIcon::new(record)
            .size(px(icon_size))
            .into_any_element()
    } else {
        Icon::new(record)
            .size(px(icon_size))
            .text_color(icon_color)
            .into_any_element()
    };

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded_md()
        .hover(move |style| style.bg(hover))
        .child(icon)
        .child(
            div()
                .w_full()
                .text_center()
                .text_xs()
                .text_color(muted)
                .truncate()
                .child(record.name),
        )
        .child(
            div()
                .w_full()
                .text_center()
                .text_xs()
                .text_color(muted)
                .truncate()
                .child(meta),
        )
        .into_any_element()
}

fn filter_records(
    sets: &[SetCatalog],
    query: &str,
    active_set: Option<&str>,
) -> Vec<&'static IconRecord> {
    sets.iter()
        .filter(|set| active_set.is_none_or(|id| set.descriptor.id == id))
        .flat_map(|set| set.icons.iter())
        .filter(|record| record.matches(query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::catalog_sets;
    use super::{Density, IconColor};

    #[test]
    fn empty_query_lists_every_enabled_icon() {
        let sets = catalog_sets();
        let total: usize = sets.iter().map(|set| set.icons.len()).sum();

        assert!(sets.len() >= 4);
        assert_eq!(super::filter_records(&sets, "", None).len(), total);
    }

    #[test]
    fn search_spans_every_set() {
        let sets = catalog_sets();
        let hits = super::filter_records(&sets, "arrow-left", None);

        for id in ["remix", "phosphor", "lucide", "kubai"] {
            assert!(
                hits.iter().any(|record| record.set == id),
                "missing search hit for {id}"
            );
        }
    }

    #[test]
    fn set_filter_restricts_results() {
        let sets = catalog_sets();
        let phosphor = super::filter_records(&sets, "", Some("phosphor"));

        assert_eq!(
            phosphor.len(),
            sets.iter()
                .find(|set| set.descriptor.id == "phosphor")
                .unwrap()
                .icons
                .len()
        );
        assert!(phosphor.iter().all(|record| record.set == "phosphor"));
    }

    #[test]
    fn style_terms_match_phosphor_weights() {
        let sets = catalog_sets();
        let hits = super::filter_records(&sets, "duotone", Some("phosphor"));

        assert!(!hits.is_empty());
        assert!(hits.iter().all(|record| record.style == Some("duotone")));
    }

    #[test]
    fn unmatched_query_is_empty() {
        let sets = catalog_sets();
        assert!(super::filter_records(&sets, "no-such-icon-anywhere", None).is_empty());
    }

    #[test]
    fn density_presets_trade_columns_for_height() {
        assert!(Density::Compact.columns() > Density::Comfortable.columns());
        assert!(Density::Comfortable.columns() > Density::Spacious.columns());
        assert!(Density::Compact.row_height() < Density::Comfortable.row_height());
        assert!(Density::Comfortable.row_height() < Density::Spacious.row_height());
    }

    #[test]
    fn color_choices_have_distinct_labels() {
        let mut labels = IconColor::SWATCHES.map(IconColor::label).to_vec();
        labels.push(IconColor::Auto.label());
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), 6);
    }
}
