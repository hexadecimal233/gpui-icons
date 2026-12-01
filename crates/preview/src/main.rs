use std::rc::Rc;

use gpui_icons_remix::{Icon, IconName, REMIX_ICON_VERSION};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::*;

const COLUMNS: usize = 6;
const ROW_HEIGHT: f32 = 96.;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);

            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Remix Icon".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(80.), px(80.)),
                    size(px(1120.), px(820.)),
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
    filtered: Rc<Vec<IconName>>,
    scroll: UniformListScrollHandle,
    _subscription: Subscription,
}

impl Preview {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search icon names or categories"));
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.refilter(cx);
            }
        });

        let focus = input.focus_handle(cx);
        window.focus(&focus, cx);

        Self {
            input,
            filtered: Rc::new(IconName::ALL.to_vec()),
            scroll: UniformListScrollHandle::new(),
            _subscription: subscription,
        }
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).value().to_string();
        self.filtered = Rc::new(filter_icons(&query));
        self.scroll.scroll_to_item_strict(0, ScrollStrategy::Top);
        cx.notify();
    }
}

impl Render for Preview {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let total = IconName::COUNT;
        let shown = self.filtered.len();
        let rows = shown.div_ceil(COLUMNS);

        let background = cx.theme().background;
        let foreground = cx.theme().foreground;
        let muted = cx.theme().muted_foreground;
        let border = cx.theme().border;

        let filtered = Rc::clone(&self.filtered);
        let scroll = self.scroll.clone();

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
                    .py_3()
                    .border_b_1()
                    .border_color(border)
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Remix Icon"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(format!("{REMIX_ICON_VERSION} · {shown} / {total} icons")),
                    )
                    .child(div().flex_1())
                    .child(Input::new(&self.input).cleanable(true).w(px(320.))),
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
                                    Some(icon) => icon_cell(*icon, foreground, muted, hover),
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

fn icon_cell(icon: IconName, foreground: Hsla, muted: Hsla, hover: Hsla) -> AnyElement {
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
        .child(Icon::new(icon).size(px(26.)).text_color(foreground))
        .child(
            div()
                .w_full()
                .text_center()
                .text_xs()
                .text_color(muted)
                .truncate()
                .child(icon.name()),
        )
        .into_any_element()
}

fn filter_icons(query: &str) -> Vec<IconName> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return IconName::ALL.to_vec();
    }

    IconName::ALL
        .iter()
        .copied()
        .filter(|icon| {
            let name = icon.name();
            let category = icon.category().label().to_lowercase();
            terms
                .iter()
                .all(|term| name.contains(term.as_str()) || category.contains(term.as_str()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui_icons_remix::IconName;

    #[test]
    fn empty_query_lists_every_icon() {
        assert_eq!(super::filter_icons("").len(), IconName::COUNT);
        assert_eq!(super::filter_icons("   ").len(), IconName::COUNT);
    }

    #[test]
    fn matches_names_case_insensitively() {
        let matches = super::filter_icons("ARROW-LEFT");

        assert!(matches.contains(&IconName::ArrowLeftLine));
        assert!(!matches.contains(&IconName::Heart3Line));
    }

    #[test]
    fn matches_categories_and_multiple_terms() {
        let matches = super::filter_icons("user faces");

        assert!(!matches.is_empty());
        assert!(matches.contains(&IconName::UserFill));
        assert!(
            matches
                .iter()
                .all(|icon| icon.category().label() == "User & Faces")
        );
    }

    #[test]
    fn supports_digit_led_icons() {
        assert!(super::filter_icons("4k").contains(&IconName::Icon4KFill));
        assert!(super::filter_icons("24 hours").contains(&IconName::Icon24HoursLine));
    }

    #[test]
    fn unmatched_query_is_empty() {
        assert!(super::filter_icons("no-such-remix-icon-name").is_empty());
    }
}
