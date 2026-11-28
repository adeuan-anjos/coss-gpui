//! Página Button — mesmo roteiro de coss.com/ui/docs/components/button.

use coss_gpui::kit::{AnyElement, Context, IntoElement, Window};
use coss_gpui::{Button, ButtonSize, ButtonVariant, IconName};

use crate::app::DocsApp;
use crate::page::{Block, Preview};

fn variant(id: &'static str, variant: ButtonVariant, label: &'static str) -> AnyElement {
    Button::new(id)
        .variant(variant)
        .label(label)
        .into_any_element()
}

fn size(id: &'static str, size: ButtonSize) -> AnyElement {
    Button::new(id)
        .size(size)
        .label("Button")
        .into_any_element()
}

fn icon(id: &'static str, size: ButtonSize) -> AnyElement {
    Button::new(id)
        .size(size)
        .icon(IconName::Plus)
        .accessibility_label("Add")
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Button",
        description: "A button or a component that looks like a button.",
    },
    Block::Preview(Preview {
        id: "hero",
        width: None,
        code: r#"Button::new("button").label("Button")"#,
        render: |_, _, _| variant("hero-button", ButtonVariant::Default, "Button"),
    }),
    Block::H2("Installation"),
    Block::Text("Add `coss-gpui` to your `Cargo.toml`:"),
    Block::Code(
        r#"[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.2.3" }"#,
    ),
    Block::Text(
        "Call `coss_gpui::init(cx)` once at startup. Use the GPUI re-exported in `coss_gpui::kit`, so your app and the components share the same GPUI version.",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::Button;"),
    Block::Code(r#"Button::new("button").label("Button")"#),
    Block::H2("Link"),
    Block::Text(
        "Use `href` to make a button open an address when clicked. Assistive technology announces it as a link.",
    ),
    Block::Code(
        r#"Button::new("login")
    .href("https://example.com/login")
    .label("Login")"#,
    ),
    Block::H2("API Reference"),
    Block::Text(
        "Built on the unstyled `Button` from `gpui-base`, which provides focus, keyboard activation (Enter and Space) and accessibility.",
    ),
    Block::H3("Button"),
    Block::Text("A button component with variant, size, and loading states."),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "variant",
                "ButtonVariant",
                "Default",
                "Controls the button styling: Default, Destructive, DestructiveOutline, Ghost, Link, Outline, Secondary",
            ],
            &[
                "size",
                "ButtonSize",
                "Default",
                "Controls the button size: Default, Icon, IconLg, IconSm, IconXl, IconXs, Lg, Sm, Xl, Xs",
            ],
            &[
                "loading",
                "bool",
                "false",
                "Shows a spinner and forces disabled button behavior while loading",
            ],
            &[
                "disabled",
                "bool",
                "false",
                "Blocks pointer and keyboard activation",
            ],
            &[
                "href",
                "SharedString",
                "-",
                "Opens the address when clicked",
            ],
            &[
                "label / icon / spinner",
                "-",
                "-",
                "Content, rendered in the order it is added",
            ],
            &["on_click", "Fn(&ClickEvent, ..)", "-", "Activation handler"],
        ],
    },
    Block::Text("When `loading` is `true`, the component:"),
    Block::Bullets(&[
        "Renders a spinner over the content",
        "Forces disabled behavior",
        "Marks the button as disabled for assistive technology",
        "Preserves button width by hiding content visually instead of removing it",
    ]),
    Block::H2("Examples"),
    Block::H3("Default"),
    Block::Preview(Preview {
        id: "default",
        width: None,
        code: r#"Button::new("button").label("Button")"#,
        render: |_, _, _| variant("default-button", ButtonVariant::Default, "Button"),
    }),
    Block::H3("Outline"),
    Block::Preview(Preview {
        id: "outline",
        width: None,
        code: r#"Button::new("outline")
    .variant(ButtonVariant::Outline)
    .label("Outline")"#,
        render: |_, _, _| variant("outline-button", ButtonVariant::Outline, "Outline"),
    }),
    Block::H3("Secondary"),
    Block::Preview(Preview {
        id: "secondary",
        width: None,
        code: r#"Button::new("secondary")
    .variant(ButtonVariant::Secondary)
    .label("Secondary")"#,
        render: |_, _, _| variant("secondary-button", ButtonVariant::Secondary, "Secondary"),
    }),
    Block::H3("Destructive"),
    Block::Preview(Preview {
        id: "destructive",
        width: None,
        code: r#"Button::new("delete")
    .variant(ButtonVariant::Destructive)
    .label("Delete")"#,
        render: |_, _, _| variant("destructive-button", ButtonVariant::Destructive, "Delete"),
    }),
    Block::H3("Destructive Outline"),
    Block::Preview(Preview {
        id: "destructive-outline",
        width: None,
        code: r#"Button::new("delete")
    .variant(ButtonVariant::DestructiveOutline)
    .label("Delete")"#,
        render: |_, _, _| {
            variant(
                "destructive-outline-button",
                ButtonVariant::DestructiveOutline,
                "Delete",
            )
        },
    }),
    Block::H3("Ghost"),
    Block::Preview(Preview {
        id: "ghost",
        width: None,
        code: r#"Button::new("ghost")
    .variant(ButtonVariant::Ghost)
    .label("Ghost")"#,
        render: |_, _, _| variant("ghost-button", ButtonVariant::Ghost, "Ghost"),
    }),
    Block::H3("Link"),
    Block::Preview(Preview {
        id: "link",
        width: None,
        code: r#"Button::new("link")
    .variant(ButtonVariant::Link)
    .label("Link")"#,
        render: |_, _, _| variant("link-button", ButtonVariant::Link, "Link"),
    }),
    Block::H3("Extra-small Size"),
    Block::Preview(Preview {
        id: "xs",
        width: None,
        code: r#"Button::new("button").size(ButtonSize::Xs).label("Button")"#,
        render: |_, _, _| size("xs-button", ButtonSize::Xs),
    }),
    Block::H3("Small Size"),
    Block::Preview(Preview {
        id: "sm",
        width: None,
        code: r#"Button::new("button").size(ButtonSize::Sm).label("Button")"#,
        render: |_, _, _| size("sm-button", ButtonSize::Sm),
    }),
    Block::H3("Large Size"),
    Block::Preview(Preview {
        id: "lg",
        width: None,
        code: r#"Button::new("button").size(ButtonSize::Lg).label("Button")"#,
        render: |_, _, _| size("lg-button", ButtonSize::Lg),
    }),
    Block::H3("Extra-large Size"),
    Block::Preview(Preview {
        id: "xl",
        width: None,
        code: r#"Button::new("button").size(ButtonSize::Xl).label("Button")"#,
        render: |_, _, _| size("xl-button", ButtonSize::Xl),
    }),
    Block::H3("Disabled"),
    Block::Preview(Preview {
        id: "disabled",
        width: None,
        code: r#"Button::new("button").disabled(true).label("Button")"#,
        render: |_, _, _| {
            Button::new("disabled-button")
                .disabled(true)
                .label("Button")
                .into_any_element()
        },
    }),
    Block::H3("Icon"),
    Block::Preview(Preview {
        id: "icon",
        width: None,
        code: r#"Button::new("add")
    .size(ButtonSize::Icon)
    .icon(IconName::Plus)
    .accessibility_label("Add")"#,
        render: |_, _, _| icon("icon-button", ButtonSize::Icon),
    }),
    Block::H3("Icon Small Size"),
    Block::Preview(Preview {
        id: "icon-sm",
        width: None,
        code: r#"Button::new("add")
    .size(ButtonSize::IconSm)
    .icon(IconName::Plus)
    .accessibility_label("Add")"#,
        render: |_, _, _| icon("icon-sm-button", ButtonSize::IconSm),
    }),
    Block::H3("Icon Large Size"),
    Block::Preview(Preview {
        id: "icon-lg",
        width: None,
        code: r#"Button::new("add")
    .size(ButtonSize::IconLg)
    .icon(IconName::Plus)
    .accessibility_label("Add")"#,
        render: |_, _, _| icon("icon-lg-button", ButtonSize::IconLg),
    }),
    Block::H3("With Icon"),
    Block::Preview(Preview {
        id: "with-icon",
        width: None,
        code: r#"Button::new("download")
    .icon(IconName::Download)
    .label("Download")"#,
        render: |_, _, _| {
            Button::new("with-icon-button")
                .icon(IconName::Download)
                .label("Download")
                .into_any_element()
        },
    }),
    Block::H3("With Link"),
    Block::Preview(Preview {
        id: "with-link",
        width: None,
        code: r#"Button::new("link")
    .href("https://coss.com/ui")
    .label("Link")"#,
        render: |_, _, _| {
            Button::new("with-link-button")
                .href("https://coss.com/ui")
                .label("Link")
                .into_any_element()
        },
    }),
    Block::H3("Loading (Built-in Prop)"),
    Block::Preview(Preview {
        id: "loading",
        width: None,
        code: r#"Button::new("submit")
    .loading(self.submitting)
    .label("Submit")
    .on_click(cx.listener(|this, _, _, cx| {
        this.submitting = true;
        cx.notify();
        // ...volta a false depois de 1 segundo
    }))"#,
        render: loading_builtin,
    }),
    Block::H3("Loading (Custom Composition)"),
    Block::Preview(Preview {
        id: "loading-custom",
        width: None,
        code: r#"Button::new("loading")
    .disabled(true)
    .spinner()
    .label("Loading...")"#,
        render: |_, _, _| {
            Button::new("loading-custom-button")
                .disabled(true)
                .spinner()
                .label("Loading...")
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`transition-shadow`: the focus ring appears at once instead of fading in over 150 ms.",
        "`render` with any element: only a link (`href`) is available besides the button itself.",
        "The touch target of `pointer-coarse` (`after:min-h-11 after:min-w-11`): GPUI does not tell coarse pointers apart.",
        "The mobile sizes (`h-9`, `text-base`, 18 px icons below `sm`): only the desktop sizes are ported.",
        "The dark Outline and Destructive Outline highlight while pressed (`dark:before:shadow-[0_-1px_white/2%]`): the top highlight disappears instead of dimming to 2%.",
        "The `before:` highlight sits over the border band in CSS; here it is a 1 px inset shadow inside the border.",
    ]),
];

fn loading_builtin(app: &DocsApp, _: &mut Window, cx: &mut Context<DocsApp>) -> AnyElement {
    Button::new("loading-button")
        .loading(app.submitting)
        .label("Submit")
        .on_click(cx.listener(|this, _, _, cx| this.submit(cx)))
        .into_any_element()
}
