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
- **Checked against the original.** Components that come from coss ui are compared with its website, in measurements and pixels, using the modified GPUI and the Cal Sans font.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.15.12" }
```

It builds on the official GPUI. For blurred backdrops and rendering that matches coss ui, turn on the optional [modified GPUI](#modified-gpui).

## Quick start

A window with one button:

```rust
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
            .detach_and_log_err(cx);
    });
}
```

Use the GPUI re-exported at `coss_gpui::kit`, so your app and the components share the same version. The components follow the font you set on the window.

## Components

### From coss ui

- **Actions:** Button, Group, Toggle, Toggle Group, Segmented Control, Toolbar
- **Forms:** Autocomplete, Combobox, Composer, Field, Form, Input, Input Group, Label, Slider, Switch, Textarea
- **Overlays:** Alert Dialog, Command, Context Menu, Dialog, Drawer, Menu, Popover, Toast, Tooltip
- **Layout:** Card, Collapsible, Frame, Scroll Area, Separator, Sidebar, Tabs
- **Display:** Avatar, Badge, Empty, Kbd, Progress, Skeleton, Spinner
- **Chat:** messages, bubbles, reactions, replies, mentions, delivery states

### Extensions

These do not exist in coss ui. They are built from the same parts and follow the same style.

- **Chat:** virtualized history, text selection, link previews, photos, albums, videos, stickers, voice messages, documents, locations, attachments
- **Media:** Media Viewer, Photo Editor, player controls, thumbnail strip, page navigator, zoom controls
- **AI agents:** Status Spinner (spinner to check), Matrix Loader, Shimmer, Thinking States, Reasoning, Chain of Thought, Tool Call, Plan, Subagent, Terminal, Streaming Text, Sources, Answer Versions, Code Diff, Artifact, Code Block, Agent Questions, Confirmation, Suggestions, Model Selector, Context Usage, Agent Bot, Voice Orb, Voice Wave, Dictation (live text in the Composer), Voice Call, Voice Caption, Voice Selector, Transcript
- **App:** Item, Item List, Sortable List, Data Table (millions of rows), Charts (line, area, bar, pie), Activity Calendar, Split Bar, Resizable panels, Radial Menu, Fan Menu, Folder Tabs, Page Tabs (close, add, drag), Drag and Drop, Conversation Row, Expandable Search, Search Results, Dialog Navigation, Window Controls

### Not ported yet

Accordion, Alert, Breadcrumb, Calendar, Combobox, Fieldset, Form, Meter, Number Field, OTP Field, Pagination, Preview Card, Radio Group, Select and Sheet. Dialog and Sidebar are partial.

## Documentation

The documentation is a desktop app that shows the components running, with examples and code:

```sh
git clone https://github.com/adeuan-anjos/coss-gpui
cd coss-gpui
cargo run -p coss-gpui-docs
```

Each component page lists what was left out of the original under "Not ported".

## Modified GPUI

[gpui-anjos](https://github.com/adeuan-anjos/gpui-anjos) is our public GPUI fork. It is optional:

| | Official GPUI | gpui-anjos |
|---|---|---|
| Components, sizes and colors | Same | Same |
| Blurred backdrops | Solid or translucent | Blurred (Windows) |
| Mouse wheel | Smooth, as in Chrome | Smooth, as in Chrome |
| Keyboard scrolling | GPUI default | Smooth, as in Chrome |
| Shadows, text layout and emoji | GPUI default | As in the browser |
| Grab cursors on Windows | Link hand | Open and closed hands |
| Video frames | Copied through memory | Straight from the GPU (Windows) |
| Cal Sans, the coss ui font | Tight letter spacing in small text | As on the website |

To use it, enable the feature and patch GPUI in your app. Cargo only applies patches from the project being built, so each app needs its own copy:

```toml
[dependencies]
coss-gpui = { git = "https://github.com/adeuan-anjos/coss-gpui", tag = "v0.15.12", features = ["gpui-anjos"] }

[patch.crates-io]
gpui = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "76e2f438a6b14c49df113aded55ffd5e6713063a" }
gpui_platform_windows = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "76e2f438a6b14c49df113aded55ffd5e6713063a" }
gpui_renderer_d3d11 = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "76e2f438a6b14c49df113aded55ffd5e6713063a" }
gpui_platform_apple = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "76e2f438a6b14c49df113aded55ffd5e6713063a" }
gpui_renderer_wgpu = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "76e2f438a6b14c49df113aded55ffd5e6713063a" }
gpui-base = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "76e2f438a6b14c49df113aded55ffd5e6713063a" }
```

With the feature on, `coss_gpui::FONT_SANS` and `coss_gpui::font_variations()` give you the coss ui font at the root of the window.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). To report a vulnerability, follow [SECURITY.md](SECURITY.md).

## License and credits

[MIT](LICENSE). Based on [coss ui](https://github.com/cosscom/ui) (MIT) and built on [GPUI Kit](https://gpui-kit.com). Includes the Cal Sans font (OFL-1.1) and Lucide icons (ISC). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
