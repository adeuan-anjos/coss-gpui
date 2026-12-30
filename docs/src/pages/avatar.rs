//! Página Avatar — mesmo roteiro de coss.com/ui/docs/components/avatar.

use coss_gpui::kit::{IntoElement, ParentElement as _};
use coss_gpui::{ActiveTheme as _, Avatar, AvatarGroup, IconName, Topmost, theme::radius};

use crate::page::{Block, Preview};
use crate::pages::util::{col, photo, row};

const SIZES: [f32; 5] = [16., 24., 32., 40., 48.];

fn group(topmost: Topmost) -> coss_gpui::kit::AnyElement {
    AvatarGroup::new()
        .topmost(topmost)
        .avatar(Avatar::new().image(photo(0)).fallback("FK"))
        .avatar(Avatar::new().image(photo(1)).fallback("NE"))
        .avatar(Avatar::new().image(photo(2)).fallback("EW"))
        .count("+2")
        .into_any_element()
}

pub const BLOCKS: &[Block] = &[
    Block::Title {
        title: "Avatar",
        description: "An image element with a fallback for representing the user.",
    },
    Block::Preview(Preview {
        id: "avatar-hero",
        width: None,
        code: r#"Avatar::new().image(photo).fallback("LT")"#,
        render: |_, _, _| {
            Avatar::new()
                .image(photo(0))
                .fallback("LT")
                .into_any_element()
        },
    }),
    Block::H2("Installation"),
    Block::Text(
        "Part of `coss-gpui`; see the Button page for the dependency. The photos on this page are drawings embedded in the docs app (the coss site loads photos from Unsplash; this app downloads nothing).",
    ),
    Block::H2("Usage"),
    Block::Code("use coss_gpui::{Avatar, AvatarGroup};"),
    Block::Code(
        r#"Avatar::new()
    .image("https://example.com/photo.jpg")
    .fallback(Avatar::initials("Luke Tracy"))"#,
    ),
    Block::H2("Sizing"),
    Block::Text(
        "Every dimension of an avatar comes from its size. It defaults to 32 px, and the font size (37.5%), the group overlap, the gap and the initials nudge are all derived from it.",
    ),
    Block::Code(
        r#"Avatar::new().size(48.)
AvatarGroup::new().size(24.)"#,
    ),
    Block::Preview(Preview {
        id: "avatar-sizes",
        width: None,
        code: r#"for size in [16., 24., 32., 40., 48.] {
    Avatar::new().size(size).image(photo).fallback("AV")
}
for size in [16., 24., 32., 40., 48.] {
    Avatar::new().size(size).fallback("AV")
}"#,
        render: |_, _, _| {
            col(16.)
                .child(row(16.).children(
                    SIZES.map(|size| Avatar::new().size(size).image(photo(0)).fallback("AV")),
                ))
                .child(row(16.).children(SIZES.map(|size| Avatar::new().size(size).fallback("AV"))))
                .into_any_element()
        },
    }),
    Block::H2("API Reference"),
    Block::H3("Avatar"),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "size",
                "f32",
                "32.",
                "Diameter (--avatar-size); the text follows at 37.5%",
            ],
            &[
                "radius",
                "f32",
                "circle",
                "Corner radius, like className=\"rounded-md\"",
            ],
            &[
                "image",
                "impl Into<ImageSource>",
                "-",
                "AvatarImage: covers the fallback once loaded (object-cover)",
            ],
            &[
                "fallback",
                "SharedString",
                "-",
                "AvatarFallback: shown without a photo, while it loads or if it fails",
            ],
            &[
                "icon",
                "IconName",
                "-",
                "An icon in the fallback instead of the text, half the size of the avatar",
            ],
            &[
                "fallback_color / fallback_background",
                "Hsla",
                "inherited / --border",
                "Colors of the fallback, like its className",
            ],
            &[
                "Avatar::initials",
                "&str -> SharedString",
                "-",
                "First letter of the first two words",
            ],
        ],
    },
    Block::H3("AvatarImage"),
    Block::Text(
        "The photo, set with `image`. GPUI loads it in the background; the fallback shows from the first frame until it is ready, like `AvatarFallback` without a `delay`.",
    ),
    Block::H3("AvatarFallback"),
    Block::Text(
        "`bg-border` circle with the initials, set with `fallback`, or an icon, set with `icon`.",
    ),
    Block::H3("AvatarGroup"),
    Block::Text(
        "Lays out overlapping avatars, each one 30% over the previous with a gap of size / 16. The original cuts that gap out with `mask-image`, so it stays transparent on images and gradients; GPUI has no masks, so here the gap is a ring in the color of the surface behind the group (`surface`, `--background` by default). On a plain surface both look the same.",
    ),
    Block::Table {
        head: &["Method", "Type", "Default", "Description"],
        rows: &[
            &[
                "topmost",
                "Topmost",
                "First",
                "Which end of the stack stays a whole circle",
            ],
            &["size", "f32", "32.", "Size of every avatar in the group"],
            &["overlap", "f32", "size × 0.3", "--avatar-overlap"],
            &["gap", "f32", "size / 16", "--avatar-gap"],
            &["surface", "Hsla", "--background", "Color of the gap"],
            &[
                "avatar / count",
                "Avatar / text",
                "-",
                "Adds an avatar or the AvatarGroupCount chip",
            ],
        ],
    },
    Block::H3("AvatarGroupCount"),
    Block::Text(
        "The \"+N\" chip that ends a group, in `--muted-foreground`: `AvatarGroup::count(\"+2\")`.",
    ),
    Block::H2("Examples"),
    Block::H3("Fallback Only"),
    Block::Preview(Preview {
        id: "avatar-fallback",
        width: None,
        code: r#"Avatar::new().fallback("LT")"#,
        render: |_, _, _| Avatar::new().fallback("LT").into_any_element(),
    }),
    Block::H3("Different Radius"),
    Block::Preview(Preview {
        id: "avatar-radius",
        width: None,
        code: r#"Avatar::new().radius(8.).image(photo).fallback("AV")
Avatar::new().radius(14.).image(photo).fallback("AV")
Avatar::new().image(photo).fallback("AV")"#,
        render: |_, _, _| {
            row(16.)
                .child(
                    Avatar::new()
                        .radius(radius::MD)
                        .image(photo(0))
                        .fallback("AV"),
                )
                .child(
                    Avatar::new()
                        .radius(radius::XL)
                        .image(photo(0))
                        .fallback("AV"),
                )
                .child(Avatar::new().image(photo(0)).fallback("AV"))
                .into_any_element()
        },
    }),
    Block::H3("Group Avatars"),
    Block::Preview(Preview {
        id: "avatar-group",
        width: None,
        code: r#"AvatarGroup::new()
    .avatar(Avatar::new().image(frida).fallback("FK"))
    .avatar(Avatar::new().image(nadia).fallback("NE"))
    .avatar(Avatar::new().image(eli).fallback("EW"))
    .count("+2")"#,
        render: |_, _, _| group(Topmost::First),
    }),
    Block::H3("Last Avatar On Top"),
    Block::Preview(Preview {
        id: "avatar-group-last",
        width: None,
        code: r#"AvatarGroup::new().topmost(Topmost::Last) /* … */"#,
        render: |_, _, _| group(Topmost::Last),
    }),
    Block::H3("Icon"),
    Block::Text(
        "Not one of the coss ui examples: the fallback takes an icon too, for what is not a person, such as a database or a folder.",
    ),
    Block::Preview(Preview {
        id: "avatar-icon",
        width: None,
        code: r#"Avatar::new().icon(IconName::User)
Avatar::new().size(40.).radius(10.).icon(IconName::Database)
Avatar::new()
    .size(40.)
    .radius(10.)
    .fallback_background(theme.muted)
    .fallback_color(theme.muted_foreground)
    .icon(IconName::Database)"#,
        render: |_, _, cx| {
            let theme = *cx.theme();
            let tile = || Avatar::new().size(40.).radius(radius::LG);
            row(16.)
                .child(Avatar::new().icon(IconName::User))
                .child(tile().icon(IconName::Database))
                .child(
                    tile()
                        .fallback_background(theme.muted)
                        .fallback_color(theme.muted_foreground)
                        .icon(IconName::Database),
                )
                .into_any_element()
        },
    }),
    Block::H2("Not ported"),
    Block::Bullets(&[
        "`AvatarImage`'s `alt`: the image takes only a source, so a loaded photo has no accessible name (the hero's \"Luke Tracy\").",
        "`render` for interactive avatars (`<Avatar render={<button />}>` or a link): Avatar is a plain element with no click, focus or role.",
        "`AvatarFallback`'s `delay`: the fallback always shows from the first frame.",
        "`AvatarImage`'s `keepMounted` and `onLoadingStatusChange`.",
        "`AvatarGroup`'s transparent `mask-image` gap: the gap is a ring in the `surface` color, so it does not stay transparent over images or gradients.",
        "`--avatar-nudge`: the initials' shift away from the clipped edge is always `(overlap + gap) × 0.3`; there is no setter to change or zero it.",
        "The `rtl:` variants of `AvatarGroup` (mirrored cut for right-to-left layouts).",
    ]),
];
