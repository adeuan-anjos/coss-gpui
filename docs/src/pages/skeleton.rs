//! Página Skeleton — mesmo roteiro de coss.com/ui/docs/components/skeleton.

use std::time::Duration;

use coss_gpui::kit::{
    AnyElement, App, FontWeight, IntoElement, ParentElement as _, Styled as _, Window, div, px,
    relative,
};
use coss_gpui::{ActiveTheme as _, Avatar, Button, ButtonSize, Icon, IconName, Skeleton};

use crate::page::{Block, Preview};
use crate::pages::util::photo;

/// `UserCardSkeleton` do exemplo original.
fn user_card_skeleton() -> Vec<AnyElement> {
    vec![
        Skeleton::new()
            .size(px(40.))
            .rounded_full()
            .into_any_element(),
        div()
            .flex()
            .flex_1()
            .flex_col()
            .child(Skeleton::new().my(px(2.)).h(px(16.)).max_w(px(216.)))
            .child(
                div()
                    .flex()
                    .max_w(px(216.))
                    .items_center()
                    .gap(px(4.))
                    .child(Skeleton::new().my(px(2.)).h(px(16.)).w(relative(0.5)))
                    .child(Skeleton::new().my(px(2.)).h(px(16.)).w(relative(0.5))),
            )
            .into_any_element(),
        // `h-7 w-19 sm:h-6 sm:w-17`
        Skeleton::new().h(px(24.)).w(px(68.)).into_any_element(),
    ]
}

/// Os usuários do `p-skeleton-1`: espera, iniciais, seguidores, foto, nome e
/// cargo.
const USERS: [(u64, &str, &str, usize, &str, &str); 3] = [
    (3000, "SJ", "15k", 0, "Sarah Johnson", "Design Engineer"),
    (
        4000,
        "MA",
        "8k",
        1,
        "Mark Bennett Andersson",
        "Product Designer",
    ),
    (3400, "AR", "12k", 2, "Alex Rivera", "UI/UX Designer"),
];

/// `UserCard`: o skeleton até a espera acabar, depois o cartão.
fn user_card(
    user: (
        u64,
        &'static str,
        &'static str,
        usize,
        &'static str,
        &'static str,
    ),
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (delay, fallback, followers, image, name, role) = user;
    // O `setTimeout` do original: conta a partir da primeira vez na tela, no
    // relógio das animações (`clock::instant`: o portão sem janela o avança).
    let start = *window
        .use_keyed_state(
            coss_gpui::kit::ElementId::Name(format!("skeleton-hero-start-{fallback}").into()),
            cx,
            |window, cx| {
                window
                    .spawn(cx, async move |cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(delay))
                            .await;
                        cx.update(|window, _| window.refresh()).ok();
                    })
                    .detach();
                coss_gpui::clock::instant()
            },
        )
        .read(cx);
    let elapsed = coss_gpui::script::var("COSS_DOCS_ELAPSED")
        .and_then(|s| s.parse::<u64>().ok())
        .map(Duration::from_millis)
        .unwrap_or_else(|| coss_gpui::clock::instant().saturating_duration_since(start));
    let loaded = elapsed >= Duration::from_millis(delay);
    let row = div().flex().items_center().gap(px(16.));
    if !loaded {
        return row.children(user_card_skeleton()).into_any_element();
    }
    let theme = cx.theme();
    row
        // `[--avatar-size:--spacing(10)]`
        .child(
            Avatar::new()
                .size(40.)
                .image(photo(image))
                .fallback(fallback),
        )
        .child(
            div()
                .flex()
                .min_w_0()
                .flex_1()
                .flex_col()
                .gap(px(4.))
                .child(
                    // `line-clamp-1 font-medium text-sm`
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .line_clamp(1)
                        .child(name),
                )
                .child(
                    // `flex items-center gap-3 text-muted-foreground text-xs`
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .text_color(theme.muted_foreground)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .child(div().truncate().child(role))
                        .child(
                            div()
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    Icon::new(IconName::UsersRound)
                                        .size(12.)
                                        .color(theme.muted_foreground),
                                )
                                .child(div().truncate().child(format!("{followers} followers"))),
                        ),
                ),
        )
        .child(
            Button::new(coss_gpui::kit::ElementId::Name(
                format!("skeleton-hero-follow-{fallback}").into(),
            ))
            .size(ButtonSize::Xs)
            .icon(IconName::UserRoundPlus)
            .label("Follow"),
        )
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Skeleton",
        description: "A placeholder for content that is loading.",
    },
    Block::Preview(Preview {
        id: "skeleton-hero",
        width: Some(368.),
        code: r#"// p-skeleton-1: cada linha é um skeleton até o "carregamento" (3 a 4 s).
div().flex().w_full().max_w(px(368.)).flex_col().gap(px(24.))
    .children(USERS.map(|user| user_card(user, window, cx)))"#,
        render: |_, window, cx| {
            div()
                .flex()
                .w_full()
                .max_w(px(368.))
                .flex_col()
                .gap(px(24.))
                .children(USERS.map(|user| user_card(user, window, cx)))
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Skeleton;"),
    Block::Code(r#"Skeleton::new().h(px(16.)).w(px(216.))"#),
    Block::Text(
        "Size and corners come from the usual style methods. The shine is the original's: a 120° band on a background fixed to the window, crossing it every 2 s, so every skeleton on screen shines as one.",
    ),
    Block::H2("API Reference"),
    Block::H3("Skeleton"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "Styled",
                "-",
                "rounded-sm",
                "Size, margins and corners, like className",
            ],
            &[
                "animate",
                "bool",
                "true",
                "false is animate-none: the band stays still at the background's origin",
            ],
            &[
                "highlight",
                "Hsla",
                "white at 64% (4% in dark mode)",
                "--skeleton-highlight",
            ],
            &[
                "ParentElement",
                "-",
                "-",
                "Content drawn over the block, like the children of the div",
            ],
        ],
    },
    Block::H2("Examples"),
    Block::H3("Skeleton Only"),
    Block::Preview(Preview {
        id: "skeleton-only",
        width: Some(368.),
        code: r#"div().flex().items_center().gap(px(16.))
    .child(Skeleton::new().size(px(40.)).rounded_full())
    .child(div().flex().flex_1().flex_col()
        .child(Skeleton::new().my(px(2.)).h(px(16.)).max_w(px(216.)))
        .child(div().flex().max_w(px(216.)).gap(px(4.))
            .child(Skeleton::new().my(px(2.)).h(px(16.)).w(relative(0.5)))
            .child(Skeleton::new().my(px(2.)).h(px(16.)).w(relative(0.5)))))
    .child(Skeleton::new().h(px(24.)).w(px(68.)))"#,
        render: |_, _, _| {
            div()
                .flex()
                .w_full()
                .max_w(px(368.))
                .items_center()
                .gap(px(16.))
                .children(user_card_skeleton())
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "The mobile sizes of the examples (`h-7 w-19` below `sm`): only the desktop sizes are ported.",
    ]),
];
