# coss-gpui

**A UI component library for Rust desktop apps, built with [GPUI](https://gpui.rs) and based on [coss ui](https://coss.com/ui).**

Buttons, menus, inputs and dialogs converted from the coss ui source, plus chat and media components in the same style. Everything is rendered by GPUI, with no browser or webview.

[Installation](#installation) · [Components](#components) · [Documentation](#documentation) · [Changelog](CHANGELOG.md)

![The coss-gpui documentation app on the Chat UI page, light theme on the left half and dark theme on the right half](.github/hero.png)

**Status:** pre-1.0, so the API may still change. Developed and tested on Windows.

*Unofficial project, not affiliated with Cal.com or coss.com.*

## Why coss-gpui

- **Consistent by default.** The sizes, colors and spacing of coss ui, in light and dark themes.
- **Behavior included.** Focus, keyboard navigation and animations, not only the looks.
- **Chat and media.** Long conversation history, voice messages, video, documents and a media viewer.
- **Checked against the original.** Components that come from coss ui are compared with its website, in measurements and pixels.

## Installation

Add the crate and the patch block to your `Cargo.toml`:

```toml
[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.14.1" }

[patch.crates-io]
gpui-pre = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
gpui-pre-windows = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
gpui-pre-apple = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
gpui-pre-wgpu = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
gpui-base = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
```

The patch block is required. Cargo only applies patches from the project being built, so each app needs its own copy. [Why a modified GPUI?](#modified-gpui)

## Quick start

A window with one button:

```rust
use coss_gpui::kit::*;
use coss_gpui::{Button, ButtonVariant, FONT_SANS, IconName, Theme, font_variations};

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::global(cx);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(FONT_SANS)
            .font_variations(font_variations())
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
```

Use the GPUI re-exported at `coss_gpui::kit`, so your app and the components share the same version.

## Components

### From coss ui

- **Actions:** Button, Group, Toggle, Toggle Group, Segmented Control, Toolbar
- **Forms:** Autocomplete, Composer, Field, Input, Input Group, Label, Slider, Switch, Textarea
- **Overlays:** Alert Dialog, Command, Context Menu, Dialog, Drawer, Menu, Popover, Toast, Tooltip
- **Layout:** Card, Collapsible, Frame, Scroll Area, Separator, Sidebar, Tabs
- **Display:** Avatar, Badge, Empty, Kbd, Progress, Skeleton, Spinner
- **Chat:** messages, bubbles, reactions, replies, mentions, delivery states

### Extensions

These do not exist in coss ui. They are built from the same parts and follow the same style.

- **Chat:** virtualized history, text selection, link previews, photos, albums, videos, stickers, voice messages, documents, locations, attachments
- **Media:** Media Viewer, Photo Editor, player controls, thumbnail strip, page navigator, zoom controls
- **App:** Item, Item List, Conversation Row, Expandable Search, Search Results, Dialog Navigation, Window Controls

### Not ported yet

Accordion, Alert, Breadcrumb, Calendar, Checkbox, Combobox, Fieldset, Form, Meter, Number Field, OTP Field, Pagination, Preview Card, Radio Group, Select, Sheet and Table. Dialog and Sidebar are partial.

## Documentation

The documentation is a desktop app that shows the components running, with examples and code:

```sh
git clone https://github.com/adeuan-anjos/coss-gpui
cd coss-gpui
cargo run -p coss-gpui-docs
```

Each component page lists what was left out of the original under "Not ported".

## Modified GPUI

coss-gpui uses [gpui-anjos](https://github.com/adeuan-anjos/gpui-anjos), a public GPUI fork. It adds what the components need to match the original, such as variable font axes and browser-like nested scrolling.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). To report a vulnerability, follow [SECURITY.md](SECURITY.md).

## License and credits

[MIT](LICENSE). Based on [coss ui](https://github.com/cosscom/ui) (MIT) and built on [GPUI Kit](https://gpui-kit.com). Includes the Cal Sans font (OFL-1.1) and Lucide icons (ISC). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
