//! Form — `apps/ui/registry/default/ui/form.tsx` do coss ui, com o envio do
//! `Form` do Base UI: o botão de enviar (ou Enter num campo) confere os campos;
//! se algum é inválido, nada é enviado e o foco vai para o primeiro deles; daí
//! em diante cada campo se confere de novo quando muda.
//!
//! O `Form` não tem desenho próprio: a coluna e os espaços vêm dos métodos de
//! estilo (`className="flex w-full max-w-64 flex-col gap-4"`).
//!
//! ```ignore
//! Form::new("form")
//!     .control(&fruit) // uma `Entity<ComboboxState>`
//!     .on_submit(move |window, cx| { /* leia os estados */ })
//!     .child(Field::new().child(/* … */))
//!     .submit(Button::new("submit").label("Submit"))
//! ```
//!
//! - Not ported: `errors` e `actionsRef` do Base UI (erros vindos do servidor) e `FormPrimitive`.

use std::rc::Rc;

use crate::button::Button;
use crate::kit::base::input::Enter;
use crate::kit::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, base::StyledExt as _, div,
    prelude::FluentBuilder as _,
};

/// Um campo que o [`Form`] confere ao enviar.
pub trait FormControl {
    /// Confere o valor (`required`) e mostra o erro; `true` se vale.
    fn check_validity(&self, window: &mut Window, cx: &mut App) -> bool;
    /// Leva o foco ao campo.
    fn focus_control(&self, window: &mut Window, cx: &mut App);
}

type SubmitHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Formulário do coss ui.
#[derive(IntoElement)]
pub struct Form {
    id: ElementId,
    controls: Vec<Rc<dyn FormControl>>,
    on_submit: Option<SubmitHandler>,
    submit: Option<Button>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Form {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            controls: Vec::new(),
            on_submit: None,
            submit: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Um campo conferido no envio, na ordem em que o foco procura o erro.
    pub fn control(mut self, control: &(impl FormControl + Clone + 'static)) -> Self {
        self.controls.push(Rc::new(control.clone()));
        self
    }

    /// `onSubmit`, só com todos os campos válidos.
    pub fn on_submit(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// O `<Button type="submit">`, depois dos filhos.
    pub fn submit(mut self, button: Button) -> Self {
        self.submit = Some(button);
        self
    }
}

impl ParentElement for Form {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Form {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Form {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (controls, on_submit) = (self.controls, self.on_submit);
        // O envio implícito do navegador: sem botão de enviar, só com um campo.
        let blocked = match &self.submit {
            Some(button) => button.is_disabled(),
            None => controls.len() > 1,
        };
        let send: SubmitHandler = Rc::new(move |window, cx| {
            let mut first_invalid = None;
            for control in &controls {
                if !control.check_validity(window, cx) && first_invalid.is_none() {
                    first_invalid = Some(control);
                }
            }
            match (first_invalid, &on_submit) {
                (Some(control), _) => control.focus_control(window, cx),
                (None, Some(on_submit)) => on_submit(window, cx),
                (None, None) => {}
            }
        });
        let enter = send.clone();
        div()
            .id(self.id)
            .role(Role::Form)
            // Enter num campo envia, como no navegador (com o botão de enviar
            // desabilitado, ou com vários campos e nenhum botão, não).
            .when(!blocked, |this| {
                this.on_action(move |_: &Enter, window, cx| enter(window, cx))
            })
            .children(self.children)
            .children(
                self.submit
                    .map(|button| button.on_click(move |_, window, cx| send(window, cx))),
            )
            .refine_style(&self.style)
    }
}
