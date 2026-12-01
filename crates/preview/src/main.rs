use std::rc::Rc;

use gpui_icons::{Icon, IconRecord, SetCatalog};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const COLUMNS: usize = 6;
const ROW_HEIGHT: f32 = 100.;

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

struct Preview {
    input: Entity<InputState>,
    sets: Vec<SetCatalog>,
    active_set: Option<&'static str>,
    filtered: Rc<Vec<&'static IconRecord>>,
    scroll: UniformListScrollHandle,
    _subscription: Subscription,
}

impl Preview {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Search icons, categories, sets or styles")
        });
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.refilter(cx);
            }
        });

        let focus = input.focus_handle(cx);
        window.focus(&focus, cx);

        let sets = gpui_icons::catalog_sets();

        Self {
            input,
            filtered: Rc::new(filter_records(&sets, "", None)),
            sets,
            active_set: None,
            scroll: UniformListScrollHandle::new(),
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
        let rows = shown.div_ceil(COLUMNS);

        let background = cx.theme().background;
        let foreground = cx.theme().foreground;
        let muted = cx.theme().muted_foreground;
        let border = cx.theme().border;

        let filtered = Rc::clone(&self.filtered);
        let scroll = self.scroll.clone();
        let active_set = self.active_set;

        let mut chips = Vec::with_capacity(self.sets.len() + 1);
        chips.push(set_chip(
            "all".into(),
            format!("all {total}"),
            active_set.is_none(),
            None,
            cx,
        ));
        for set in &self.sets {
            chips.push(set_chip(
                set.descriptor.id.into(),
                format!("{} {}", set.descriptor.name, set.icons.len()),
                active_set == Some(set.descriptor.id),
                Some(set.descriptor.id),
                cx,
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
                    .gap_2()
                    .px_4()
                    .pb_2()
                    .border_b_1()
                    .border_color(border)
                    .children(chips),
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
                    let foreground = cx.theme().foreground;
                    let muted = cx.theme().muted_foreground;
                    let hover = cx.theme().accent;

                    range
                        .map(|row| {
                            let mut row_element =
                                div().flex().flex_row().w_full().h(px(ROW_HEIGHT)).px_2();

                            for column in 0..COLUMNS {
                                let index = row * COLUMNS + column;
                                row_element = row_element.child(match filtered.get(index) {
                                    Some(record) => icon_cell(record, foreground, muted, hover),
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

fn set_chip(
    id: SharedString,
    label: String,
    selected: bool,
    set: Option<&'static str>,
    cx: &mut Context<Preview>,
) -> AnyElement {
    let accent = cx.theme().accent;
    let accent_foreground = cx.theme().accent_foreground;
    let border = cx.theme().border;
    let muted = cx.theme().muted_foreground;
    let foreground = cx.theme().foreground;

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
        .on_click(cx.listener(move |this, _, _, cx| {
            this.active_set = set;
            this.refilter(cx);
        }))
        .into_any_element()
}

fn icon_cell(
    record: &'static IconRecord,
    foreground: Hsla,
    muted: Hsla,
    hover: Hsla,
) -> AnyElement {
    let meta = match record.style {
        Some(style) => format!("{} · {style}", record.set),
        None => record.set.to_owned(),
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
        .child(Icon::new(record).size(px(26.)).text_color(foreground))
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
    use gpui_icons::catalog_sets;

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
}
