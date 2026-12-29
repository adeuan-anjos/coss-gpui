// O exemplo do README, como está lá.
use coss_gpui::kit::*;
use coss_gpui::{Button, ButtonVariant, IconName, Theme};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::global(cx);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family("Segoe UI")
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                Button::new("download")
                    .variant(ButtonVariant::Outline)
                    .icon(IconName::Download)
                    .label("Download"),
            )
    }
}

fn main() {
    coss_gpui::kit::application().run(|cx: &mut App| {
        coss_gpui::kit::init(cx);
        coss_gpui::init(cx);
        coss_gpui::kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))
            .expect("failed to open the window");
    });
}
