//! Página Item — extensão do coss-gpui (não existe no coss ui). Exemplos
//! próprios, montados só com componentes do coss-gpui.

use std::cell::RefCell;
use std::rc::Rc;

use coss_gpui::kit::{
    AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use coss_gpui::{
    ActiveTheme as _, Align, Avatar, AvatarGroup, Badge, BadgeSize, Button, ButtonSize,
    ButtonVariant, ContextMenu, Frame, FramePanel, Icon, IconName, Item, ItemContent, ItemGroup,
    ItemMedia, ItemSize, ItemVariant, Menu, MenuItem, Separator, SidebarMenuAction,
};

use crate::page::{Block, Preview};
use crate::pages::util::photo;

/// Coluna dos exemplos com vários itens.
fn stack() -> coss_gpui::kit::Div {
    div().flex().flex_col().w_full().gap(px(24.))
}

fn note(id: &'static str, variant: ItemVariant, title: &'static str, text: &'static str) -> Item {
    Item::new(id)
        .variant(variant)
        .media(ItemMedia::icon(IconName::Inbox))
        .content(ItemContent::new().title(title).description(text))
}

const PEOPLE: [(&str, &str, &str); 3] = [
    ("Ana Souza", "AS", "ana@example.com"),
    ("Bruno Lima", "BL", "bruno@example.com"),
    ("Carla Dias", "CD", "carla@example.com"),
];

/// Uma conversa do exemplo. `key` é o id estável (não a posição na lista):
/// o estado da linha e do menu acompanha a conversa se a ordem mudar.
#[derive(Clone)]
struct Chat {
    key: &'static str,
    name: &'static str,
    initials: &'static str,
    preview: &'static str,
    time: &'static str,
    unread: u32,
    pinned: bool,
    muted: bool,
    favorite: bool,
    archived: bool,
}

fn sample_chats() -> Vec<Chat> {
    let chat = |key, name, initials, preview, time, unread, pinned, muted| Chat {
        key,
        name,
        initials,
        preview,
        time,
        unread,
        pinned,
        muted,
        favorite: false,
        archived: false,
    };
    vec![
        chat(
            "ana",
            "Ana Souza",
            "AS",
            "Ana: see you at 8",
            "15:46",
            2,
            true,
            false,
        ),
        chat(
            "family",
            "Family",
            "F",
            "Bruno: photo",
            "Yesterday",
            0,
            false,
            true,
        ),
        chat(
            "carla",
            "Carla Dias",
            "CD",
            "You: deal!",
            "Monday",
            0,
            true,
            true,
        ),
    ]
}

/// A lista do exemplo e a conversa aberta, guardadas entre os quadros.
struct ChatList {
    chats: Vec<Chat>,
    selected: &'static str,
}

type Chats = Rc<RefCell<ChatList>>;

/// Muda uma conversa e redesenha.
fn update_chat(chats: &Chats, key: &'static str, window: &mut Window, f: impl FnOnce(&mut Chat)) {
    if let Some(chat) = chats
        .borrow_mut()
        .chats
        .iter_mut()
        .find(|chat| chat.key == key)
    {
        f(chat);
    }
    window.refresh();
}

/// Horário no fim da linha do nome: `text-xs text-muted-foreground`.
fn chat_time(time: &'static str, cx: &App) -> impl IntoElement {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(cx.theme().muted_foreground)
        .child(time)
}

/// Fim da linha da prévia: favorita, silenciada, fixada e o contador.
fn chat_status(chat: &Chat, cx: &App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .when(chat.favorite, |this| {
            this.child(Icon::new(IconName::Star).size(16.).color(muted))
        })
        .when(chat.muted, |this| {
            this.child(Icon::new(IconName::BellOff).size(16.).color(muted))
        })
        .when(chat.pinned, |this| {
            this.child(Icon::new(IconName::Pin).size(16.).color(muted))
        })
        .when(chat.unread > 0, |this| {
            this.child(
                Badge::new(SharedString::from(format!(
                    "item-chats-unread-{}",
                    chat.key
                )))
                // `size="sm"` (16 px): a mesma altura dos ícones de 16 px ao
                // lado, com 2 px de folga até a seta de 20 px da linha de cima.
                // O `default` (18 px) deixava só 1 px.
                .size(BadgeSize::Sm)
                .label(chat.unread.to_string()),
            )
        })
}

/// O que o leitor de tela diz da linha: nome, prévia, horário e estado.
fn chat_label(chat: &Chat) -> String {
    let mut parts = vec![
        chat.name.to_string(),
        chat.preview.to_string(),
        chat.time.to_string(),
    ];
    if chat.unread > 0 {
        parts.push(format!("{} unread", chat.unread));
    }
    if chat.pinned {
        parts.push("pinned".into());
    }
    if chat.muted {
        parts.push("muted".into());
    }
    if chat.favorite {
        parts.push("favorite".into());
    }
    parts.join(", ")
}

/// As opções da conversa, com ações que mudam a lista: as mesmas no menu da
/// seta e no do clique direito.
fn chat_options(chats: &Chats, chat: &Chat) -> Vec<MenuItem> {
    let key = chat.key;
    let action = |label: &'static str, icon: IconName, f: fn(&mut Chat)| {
        let chats = chats.clone();
        MenuItem::new(label)
            .icon(icon)
            .on_click(move |window, _| update_chat(&chats, key, window, f))
    };
    vec![
        action("Archive chat", IconName::Archive, |chat| {
            chat.archived = true
        }),
        if chat.muted {
            action("Unmute notifications", IconName::BellOff, |chat| {
                chat.muted = false
            })
        } else {
            action("Mute notifications", IconName::BellOff, |chat| {
                chat.muted = true
            })
        },
        if chat.pinned {
            action("Unpin chat", IconName::Pin, |chat| chat.pinned = false)
        } else {
            action("Pin chat", IconName::Pin, |chat| chat.pinned = true)
        },
        if chat.unread > 0 {
            action("Mark as read", IconName::MessageSquareDot, |chat| {
                chat.unread = 0
            })
        } else {
            action("Mark as unread", IconName::MessageSquareDot, |chat| {
                chat.unread = 1
            })
        },
        if chat.favorite {
            action("Remove from favorites", IconName::Star, |chat| {
                chat.favorite = false
            })
        } else {
            action("Add to favorites", IconName::Star, |chat| {
                chat.favorite = true
            })
        },
    ]
}

/// O menu da seta da linha.
fn chat_menu(chats: &Chats, chat: &Chat, trigger: SidebarMenuAction) -> Menu {
    chat_options(chats, chat).into_iter().fold(
        Menu::new(
            SharedString::from(format!("item-chats-menu-{}", chat.key)),
            trigger,
        )
        .align(Align::End),
        Menu::item,
    )
}

/// A lista de conversas do exemplo.
fn chat_list(window: &mut Window, cx: &mut App) -> AnyElement {
    let chats: Chats = window
        .use_keyed_state("item-chats-state", cx, |_, _| {
            Rc::new(RefCell::new(ChatList {
                chats: sample_chats(),
                selected: "ana",
            }))
        })
        .read(cx)
        .clone();
    let visible: Vec<Chat> = chats
        .borrow()
        .chats
        .iter()
        .filter(|chat| !chat.archived)
        .cloned()
        .collect();
    let archived = chats
        .borrow()
        .chats
        .iter()
        .filter(|chat| chat.archived)
        .count();
    let selected = chats.borrow().selected;
    let mut group = ItemGroup::new("item-chats-group").gap(4.);
    let all_keys: Vec<&'static str> = chats.borrow().chats.iter().map(|chat| chat.key).collect();
    for chat in visible.iter() {
        // A foto acompanha a conversa (posição na lista completa), não a
        // posição entre as visíveis.
        let index = all_keys
            .iter()
            .position(|key| *key == chat.key)
            .unwrap_or(0);
        let key = chat.key;
        let on_select = chats.clone();
        let menu_chats = chats.clone();
        let menu_chat = chat.clone();
        let options = chat_options(&chats, chat);
        group = group.item(
            Item::new(SharedString::from(format!("item-chats-chat-{key}")))
                .accessibility_label(chat_label(chat))
                .selected(key == selected)
                .on_click(move |_, window, _| {
                    // Abrir a conversa marca como lida.
                    on_select.borrow_mut().selected = key;
                    update_chat(&on_select, key, window, |chat| chat.unread = 0);
                })
                .media(ItemMedia::new(
                    Avatar::new()
                        .size(40.)
                        .image(photo(index % 3))
                        .fallback(chat.initials),
                ))
                .content({
                    let content = ItemContent::new()
                        .title(chat.name)
                        .title_end(chat_time(chat.time, cx))
                        .description(chat.preview);
                    // Sem status, nada no fim (nem o espaço dele).
                    if chat.unread > 0 || chat.pinned || chat.muted || chat.favorite {
                        content.description_end(chat_status(chat, cx))
                    } else {
                        content
                    }
                })
                // A seta do menu: o SidebarMenuAction do coss, que aparece com o
                // hover ou o foco do teclado na linha (`showOnHover`) e abre o
                // próprio espaço empurrando o horário (`slide_in`, extensão).
                // `ml-1` é o espaço até o horário; `-me-0.5` centra o ícone de
                // 16 px dele sobre os ícones de 16 px da linha de baixo.
                .title_action(move |group| {
                    let trigger = SidebarMenuAction::new(SharedString::from(format!(
                        "item-chats-action-{key}"
                    )))
                    .icon(IconName::ChevronDown)
                    .accessibility_label(format!("Options for {}", menu_chat.name))
                    .show_on_hover(group)
                    .slide_in()
                    .ml(px(4.))
                    .mr(px(-2.));
                    chat_menu(&menu_chats, &menu_chat, trigger)
                        .on_open_change(group.on_open_change())
                })
                // O clique direito em qualquer ponto da linha: as mesmas opções.
                .context_menu(
                    SharedString::from(format!("item-chats-context-{key}")),
                    move |menu| options.into_iter().fold(menu, ContextMenu::item),
                ),
        );
    }
    let restore = chats.clone();
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(16.))
        .child(group)
        .when(archived > 0, |this| {
            this.child(
                Button::new("item-chats-unarchive")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .label(format!("Unarchive {archived}"))
                    .on_click(move |_, window, _| {
                        for chat in &mut restore.borrow_mut().chats {
                            chat.archived = false;
                        }
                        window.refresh();
                    }),
            )
        })
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Item",
        description: "A row with media, a title, a description and actions, for lists of people, conversations or files.",
    },
    Block::Preview(Preview {
        id: "item-hero",
        width: Some(448.),
        code: r#"Item::new("ana")
    .variant(ItemVariant::Outline)
    .media(ItemMedia::new(Avatar::new().size(40.).image(photo).fallback("AS")))
    .content(ItemContent::new().title("Ana Souza").description("Online"))
    .action(Button::new("call").variant(ButtonVariant::Outline).size(ButtonSize::Sm).label("Call"))"#,
        render: |_, _, _| {
            Item::new("item-hero-ana")
                .variant(ItemVariant::Outline)
                .media(ItemMedia::new(
                    Avatar::new().size(40.).image(photo(0)).fallback("AS"),
                ))
                .content(ItemContent::new().title("Ana Souza").description("Online"))
                .action(
                    Button::new("item-hero-call")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .label("Call"),
                )
                .into_any_element()
        },
    }),
    Block::Text(
        "Not part of coss ui: a coss-gpui extension. It draws no surface of its own: the outline variant is the FramePanel surface, the muted variant the Frame background, the focus ring the Button's, and the texts the Frame title and description.",
    ),
    Block::H2("Installation"),
    Block::Text("Part of `coss-gpui`; see the Button page for the dependency."),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Item, ItemContent, ItemGroup, ItemMedia, ItemSize, ItemVariant};"),
    Block::Code(
        r#"Item::new("item")
    .media(ItemMedia::icon(IconName::Inbox))
    .content(ItemContent::new().title("Title").description("Description"))
    .action(Button::new("action").label("Action"))"#,
    ),
    Block::H2("Examples"),
    Block::H3("Conversation list"),
    Block::Text(
        "Rows sit 4 px apart, like the coss Sidebar menu (`gap-1`), so the hovered row and the selected one never touch. Each row is a hover group: its SidebarMenuAction shows on hover or keyboard focus (`show_on_hover`) and, as a coss-gpui extension, slides the time aside (`slide_in`); it stays while its menu is open, and the row stays highlighted. A right-click anywhere on the row opens the same options at the pointer (`context_menu`), without opening the chat.",
    ),
    Block::Preview(Preview {
        id: "item-chats",
        width: Some(384.),
        code: r#"Item::new("chat")
    .on_click(|_, _, _| {})
    .selected(true)
    .media(ItemMedia::new(Avatar::new().size(40.).fallback("AS")))
    .content(
        ItemContent::new()
            .title("Ana Souza")
            .title_end(time("15:46"))
            .description("Ana: see you at 8")
            .description_end(status /* muted, pinned, Badge::new("unread").size(BadgeSize::Sm).label("2") */),
    )
    .accessibility_label("Ana Souza, Ana: see you at 8, 15:46, 2 unread, pinned")
    .title_action(|group| {
        Menu::new("chat-menu-ana", SidebarMenuAction::new("chat-action-ana")
            .icon(IconName::ChevronDown)
            .accessibility_label("Options for Ana Souza")
            .show_on_hover(group)
            .slide_in()
            .ml(px(4.))
            .mr(px(-2.)))
        .align(Align::End)
        .on_open_change(group.on_open_change()) /* … */
    })
    .context_menu("chat-context-ana", |menu| {
        menu.item(MenuItem::new("Archive chat").icon(IconName::Archive)) /* … */
    })"#,
        render: |_, window, cx| chat_list(window, cx),
    }),
    Block::H3("Variant"),
    Block::Preview(Preview {
        id: "item-variant",
        width: Some(448.),
        code: r#"Item::new("default") /* … */
Item::new("outline").variant(ItemVariant::Outline) /* … */
Item::new("muted").variant(ItemVariant::Muted) /* … */"#,
        render: |_, _, _| {
            stack()
                .child(note(
                    "item-variant-default",
                    ItemVariant::Default,
                    "Default",
                    "No background and no border.",
                ))
                .child(note(
                    "item-variant-outline",
                    ItemVariant::Outline,
                    "Outline",
                    "The FramePanel surface.",
                ))
                .child(note(
                    "item-variant-muted",
                    ItemVariant::Muted,
                    "Muted",
                    "The Frame background.",
                ))
                .into_any_element()
        },
    }),
    Block::H3("Size"),
    Block::Preview(Preview {
        id: "item-size",
        width: Some(448.),
        code: r#"Item::new("default").variant(ItemVariant::Outline) /* … */
Item::new("sm").variant(ItemVariant::Outline).size(ItemSize::Sm) /* … */
Item::new("xs").variant(ItemVariant::Outline).size(ItemSize::Xs) /* … */"#,
        render: |_, _, _| {
            stack()
                .child(note(
                    "item-size-default",
                    ItemVariant::Outline,
                    "Default",
                    "For most lists.",
                ))
                .child(
                    note(
                        "item-size-sm",
                        ItemVariant::Outline,
                        "Small",
                        "Smaller image media (32 px).",
                    )
                    .size(ItemSize::Sm),
                )
                .child(
                    note(
                        "item-size-xs",
                        ItemVariant::Outline,
                        "Extra small",
                        "Tighter padding, for menus.",
                    )
                    .size(ItemSize::Xs),
                )
                .into_any_element()
        },
    }),
    Block::H3("Group"),
    Block::Preview(Preview {
        id: "item-group",
        width: Some(384.),
        code: r#"ItemGroup::new("people")
    .item(Item::new("ana").variant(ItemVariant::Outline) /* … */)
    .item(Item::new("bruno").variant(ItemVariant::Outline) /* … */)"#,
        render: |_, _, _| {
            let mut group = ItemGroup::new("item-group-people");
            for (index, (name, initials, email)) in PEOPLE.into_iter().enumerate() {
                group = group.item(
                    Item::new(("item-group-person", index))
                        .variant(ItemVariant::Outline)
                        .media(ItemMedia::new(
                            Avatar::new()
                                .size(40.)
                                .image(photo(index))
                                .fallback(initials),
                        ))
                        .content(ItemContent::new().title(name).description(email))
                        .action(
                            Button::new(("item-group-add", index))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Icon)
                                .icon(IconName::Plus)
                                .accessibility_label("Add"),
                        ),
                );
            }
            group.into_any_element()
        },
    }),
    Block::H3("In a panel"),
    Block::Text(
        "Rows that touch the edges of a FramePanel: the highlight and the focus ring round only at the ends.",
    ),
    Block::Preview(Preview {
        id: "item-flush",
        width: Some(384.),
        code: r#"FramePanel::new().padding(0.).child(column(rows.map(|(ix, row)| {
    Item::new(ix).flush(ix == 0, ix == last).on_click(/* … */)
})))"#,
        render: |_, _, _| {
            let rows = [
                ("Appearance", "Theme, font and density."),
                ("Notifications", "Sounds and badges."),
                ("Storage", "Where your files are."),
            ];
            let mut list = div().flex().flex_col();
            for (ix, (title, text)) in rows.into_iter().enumerate() {
                if ix > 0 {
                    list = list.child(Separator::horizontal());
                }
                list = list.child(
                    Item::new(("item-flush-row", ix))
                        .flush(ix == 0, ix == 2)
                        .accessibility_label(title)
                        .content(ItemContent::new().title(title).description(text))
                        .action(Icon::new(IconName::ChevronRight).size(16.))
                        .on_click(|_, window, _| window.refresh()),
                );
            }
            Frame::new()
                .panel(FramePanel::new().padding(0.).child(list))
                .into_any_element()
        },
    }),
    Block::H3("Avatar group"),
    Block::Preview(Preview {
        id: "item-avatar-group",
        width: Some(512.),
        code: r#"Item::new("team")
    .variant(ItemVariant::Outline)
    .media(ItemMedia::new(AvatarGroup::new() /* … */))
    .content(ItemContent::new().title("Project team").description("3 members"))"#,
        render: |_, _, _| {
            Item::new("item-avatar-group-team")
                .variant(ItemVariant::Outline)
                .media(ItemMedia::new(
                    AvatarGroup::new()
                        .avatar(Avatar::new().image(photo(0)).fallback("AS"))
                        .avatar(Avatar::new().image(photo(1)).fallback("BL"))
                        .avatar(Avatar::new().image(photo(2)).fallback("CD")),
                ))
                .content(
                    ItemContent::new()
                        .title("Project team")
                        .description("3 members"),
                )
                .action(
                    Button::new("item-avatar-group-invite")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline)
                        .label("Invite"),
                )
                .into_any_element()
        },
    }),
    Block::H3("Image"),
    Block::Preview(Preview {
        id: "item-image",
        width: Some(448.),
        code: r#"Item::new("photo")
    .variant(ItemVariant::Outline)
    .on_click(|_, _, _| {})
    .media(ItemMedia::image(photo))
    .content(ItemContent::new().title("beach.jpg").description("2.4 MB"))"#,
        render: |_, _, _| {
            const FILES: [(&str, &str); 2] = [("beach.jpg", "2.4 MB"), ("party.png", "1.1 MB")];
            let mut group = ItemGroup::new("item-image-group");
            for (index, (name, size)) in FILES.into_iter().enumerate() {
                group = group.item(
                    Item::new(("item-image-file", index))
                        .accessibility_label(format!("{name}, {size}"))
                        .variant(ItemVariant::Outline)
                        .on_click(|_, _, _| {})
                        .media(ItemMedia::image(photo(index)))
                        .content(ItemContent::new().title(name).description(size)),
                );
            }
            group.into_any_element()
        },
    }),
    Block::H3("Link"),
    Block::Preview(Preview {
        id: "item-link",
        width: Some(448.),
        code: r#"Item::new("settings")
    .href("https://coss.com/ui")
    .content(ItemContent::new().title("Settings").description("Notifications, privacy and storage."))
    .action(Icon::new(IconName::ChevronRight).size(16.))"#,
        render: |_, _, _| {
            Item::new("item-link-settings")
                .accessibility_label("Settings: notifications, privacy and storage")
                .href("https://coss.com/ui")
                .content(
                    ItemContent::new()
                        .title("Settings")
                        .description("Notifications, privacy and storage."),
                )
                .action(Icon::new(IconName::ChevronRight).size(16.))
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::H3("Item"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "variant",
                "ItemVariant",
                "Default",
                "Default, Outline (FramePanel surface) or Muted (Frame background)",
            ],
            &["size", "ItemSize", "Default", "Default, Sm or Xs"],
            &[
                "flush",
                "first, last: bool",
                "-",
                "A row that touches the edges of a panel; rounds only at the ends of the list",
            ],
            &[
                "header / footer",
                "impl IntoElement",
                "-",
                "Full-width rows above and below",
            ],
            &[
                "media",
                "ItemMedia",
                "-",
                "Avatar, icon or image on the left, centered",
            ],
            &[
                "content",
                "ItemContent",
                "-",
                "A title and description column; repeat for more columns",
            ],
            &["action", "impl IntoElement", "-", "Elements on the right"],
            &[
                "on_click / href",
                "Fn / SharedString",
                "-",
                "Makes the item clickable: hover, Tab focus, Enter and Space",
            ],
            &[
                "selected",
                "bool",
                "false",
                "Keeps the hover background (current item)",
            ],
            &[
                "title_action",
                "FnOnce(&HoverGroup) -> impl IntoElement",
                "-",
                "End of the title row, built with the row's hover group (a SidebarMenuAction with show_on_hover); its clicks don't reach the row",
            ],
            &[
                "context_menu",
                "id, FnOnce(ContextMenu) -> ContextMenu",
                "-",
                "Right-click menu over the whole row, opened at the pointer; the row stays highlighted and is not activated",
            ],
            &[
                "action / action_control",
                "impl IntoElement",
                "-",
                "Elements on the right; a control's clicks don't reach the row",
            ],
        ],
    },
    Block::H3("ItemMedia"),
    Block::Table {
        head: &["Constructor", "Description"],
        rows: &[
            &["new(element)", "Any element, such as an Avatar"],
            &["icon(IconName)", "A 16 px icon"],
            &["image(source)", "Cropped image, 40 px (32 sm, 24 xs)"],
        ],
    },
    Block::H3("ItemContent"),
    Block::Table {
        head: &["Method", "Type", "Description"],
        rows: &[
            &[
                "title",
                "impl IntoElement",
                "FrameTitle, one line, truncated",
            ],
            &[
                "description",
                "impl IntoElement",
                "FrameDescription, up to two lines, right under the title",
            ],
            &["end", "-", "Aligns the column to the right (a time column)"],
        ],
    },
    Block::H3("ItemGroup"),
    Block::Text(
        "A vertical list of items (`role=list`), 16 px apart (`gap`); `separator()` adds a Separator.",
    ),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "Right-to-left layouts.",
        "An Item inside a menu row: the Menu takes text items only.",
    ]),
];
