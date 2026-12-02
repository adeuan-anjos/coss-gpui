//! Cabeçalho do visualizador — **Não existe no coss ui** (extensão do
//! coss-gpui).
//!
//! Quem mandou, quando, a posição do anexo na galeria ("3 de 15"), as ações
//! (guardar, abrir em outro programa) e fechar. Fica no lugar da barra de
//! título quando o visualizador cobre a janela: a altura vem do aplicativo
//! ([`MediaViewerHeader::height`], a mesma da barra dele) e o espaço livre
//! arrasta a janela ([`MediaViewerHeader::drag_region`]).
//!
//! | Parte | Componente portado |
//! |---|---|
//! | autor | [`crate::Avatar`] (altura − 12, até 32 px), nome `text-sm font-medium`, data e posição `text-xs text-muted-foreground` (os do [`crate::ChatMessageInfo`]) |
//! | ações e fechar | [`crate::Button`] `ghost` `icon` (`icon-sm` numa barra de menos de 48 px) com [`crate::Tooltip`] |
//!
//! **Medidas.** `pl-4`, `gap-3` entre o avatar e o texto, `gap-1` entre as
//! ações; o fechar fica a `(altura − botão) / 2` da borda direita, a mesma
//! folga de cima e de baixo. As ações não dependem do tipo do anexo: nada no
//! cabeçalho anda ao trocar de foto para vídeo ou PDF.

use std::rc::Rc;

use crate::avatar::Avatar;
use crate::button::{ButtonSize, ButtonVariant};
use crate::icon::IconName;
use crate::kit::{
    AnyElement, App, ElementId, FontWeight, ImageSource, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, WindowControlArea, div,
    prelude::FluentBuilder as _, px,
};
use crate::media_controls::icon_action_sized;
use crate::theme::ActiveTheme as _;

/// Altura padrão (sem barra de título do aplicativo por cima).
pub const HEADER_HEIGHT: f32 = 56.;

/// O que um botão do cabeçalho faz ao ser clicado.
pub type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Uma ação do cabeçalho.
pub struct HeaderAction {
    /// A parte medida (`id/part`).
    pub part: &'static str,
    pub icon: IconName,
    pub label: SharedString,
    pub on_click: ActionHandler,
}

/// O cabeçalho.
#[derive(IntoElement)]
pub struct MediaViewerHeader {
    id: ElementId,
    name: SharedString,
    avatar: Option<ImageSource>,
    show_avatar: bool,
    subtitle: SharedString,
    position: Option<SharedString>,
    actions: Vec<HeaderAction>,
    close: Option<HeaderAction>,
    height: f32,
    drag_region: bool,
    end: Option<AnyElement>,
}

impl MediaViewerHeader {
    /// `id` prefixa as partes medidas (`id/header`, uma por ação).
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            avatar: None,
            show_avatar: true,
            subtitle: SharedString::default(),
            position: None,
            actions: Vec::new(),
            close: None,
            height: HEADER_HEIGHT,
            drag_region: false,
            end: None,
        }
    }

    pub fn avatar(mut self, avatar: Option<ImageSource>) -> Self {
        self.avatar = avatar;
        self
    }

    /// "Hoje às 14:32".
    /// Sem o avatar (o cabeçalho de uma tela que não é de uma pessoa: a
    /// prévia de envio, o editor de fotos).
    pub fn no_avatar(mut self) -> Self {
        self.show_avatar = false;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    /// A posição na galeria ("3 de 15"), depois da data.
    pub fn position(mut self, position: Option<SharedString>) -> Self {
        self.position = position;
        self
    }

    /// Uma ação antes do fechar.
    pub fn action(mut self, action: HeaderAction) -> Self {
        self.actions.push(action);
        self
    }

    /// O fechar, sempre o último.
    pub fn close(mut self, close: HeaderAction) -> Self {
        self.close = Some(close);
        self
    }

    /// Altura (padrão [`HEADER_HEIGHT`]); no lugar da barra de título, a dela.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// O espaço livre arrasta a janela.
    pub fn drag_region(mut self, drag: bool) -> Self {
        self.drag_region = drag;
        self
    }

    /// Um elemento depois do fechar (os controles da janela, se o aplicativo
    /// os quiser ali).
    pub fn end(mut self, end: Option<AnyElement>) -> Self {
        self.end = end;
        self
    }
}

impl RenderOnce for MediaViewerHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            name,
            avatar,
            show_avatar,
            subtitle,
            position,
            actions,
            close,
            height,
            drag_region,
            end,
        } = self;
        let compact = height < 48.;
        // O lado do botão (coss: `icon-sm` size-7, `icon` size-8): o fechar
        // fica à mesma distância da borda de cima e da direita.
        let (size, side) = if compact {
            (ButtonSize::IconSm, 28.)
        } else {
            (ButtonSize::Icon, 32.)
        };
        let edge = ((height - side) / 2.).max(0.);
        let avatar = {
            let mut a = Avatar::new()
                .size((height - 12.).clamp(20., 32.))
                .fallback(Avatar::initials(&name));
            if let Some(image) = avatar {
                a = a.image(image);
            }
            a
        };
        let detail: SharedString = match &position {
            Some(position) if !subtitle.is_empty() => format!("{subtitle} · {position}").into(),
            Some(position) => position.clone(),
            None => subtitle.clone(),
        };
        let who = div()
            .flex()
            .flex_none()
            .max_w(px(480.))
            .min_w_0()
            .items_center()
            .gap(px(12.))
            .when(show_avatar, |this| this.child(avatar))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(if compact { 16. } else { 20. }))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(theme.muted_foreground)
                            .truncate()
                            .child(detail),
                    ),
            );
        let button = |action: HeaderAction| {
            let on_click = action.on_click.clone();
            icon_action_sized(
                (&id, action.part, size),
                action.icon,
                action.label,
                ButtonVariant::Ghost,
                None,
                false,
                move |window, cx| on_click(window, cx),
            )
        };
        let spacer = div()
            .id((id.clone(), "drag"))
            .flex_1()
            .h_full()
            .when(drag_region, |this| {
                this.window_control_area(WindowControlArea::Drag)
            });
        let has_end = end.is_some();
        div()
            .relative()
            .flex()
            .flex_none()
            .h(px(height))
            .pl(px(16.))
            .when(!has_end, |this| this.pr(px(edge)))
            .items_center()
            .gap(px(8.))
            .child(who)
            .child(spacer)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.))
                    .children(actions.into_iter().map(button))
                    .children(close.map(button)),
            )
            .children(end)
            .children(crate::probe::here(
                || crate::probe::key(&id, "header"),
                "viewer-header",
                crate::probe::square(),
                Some(height),
            ))
    }
}
