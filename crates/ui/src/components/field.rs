use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::v_flex;
use gpui_kit::*;

use super::{Icon, Label, Tone};
use crate::theme::{
    TextRole, Theme, TypeScale as _, focus_ring, layout, line,
    motion::{self, Curve, Speed},
    radius,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Inline,
    Boxed,
    Filled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldState {
    Idle,
    Focused,
    Error,
}

/// Text input on the list keylines. `filled`: a quiet line in the content flow (the
/// composer). `boxed`: a bordered line inside a form. `inline`: just the text, for places
/// that draw their own frame (renaming a row, the palette).
#[derive(IntoElement)]
pub struct TextField {
    input: Entity<InputState>,
    variant: Variant,
    leading: Option<Icon>,
    state: FieldState,
    trailing: Option<AnyElement>,
    error: Option<SharedString>,
}

impl TextField {
    fn with(input: &Entity<InputState>, variant: Variant) -> Self {
        Self {
            input: input.clone(),
            variant,
            leading: None,
            state: FieldState::Idle,
            trailing: None,
            error: None,
        }
    }
    /// A quiet filled line in the content flow (the composer); lifts with a ring on focus.
    pub fn filled(input: &Entity<InputState>) -> Self {
        Self::with(input, Variant::Filled)
    }
    pub fn boxed(input: &Entity<InputState>) -> Self {
        Self::with(input, Variant::Boxed)
    }
    pub fn inline(input: &Entity<InputState>) -> Self {
        Self::with(input, Variant::Inline)
    }
    pub fn leading(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn state(mut self, state: FieldState) -> Self {
        self.state = state;
        self
    }
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }
    /// Error message under the field; turns the frame red.
    pub fn error(mut self, message: Option<SharedString>) -> Self {
        self.error = message;
        self
    }
}

/// gpui-component pads and sizes its text itself; the keylines and type roles decide.
fn bare_input(input: &Entity<InputState>) -> impl IntoElement {
    let (size, line_h, _) = crate::tokens::typescale::BODY;
    Input::new(input)
        .appearance(false)
        .px(px(0.))
        .text_size(px(size))
        .line_height(px(line_h))
}

impl RenderOnce for TextField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let c = theme.colors;
        let text = div()
            .flex_1()
            .min_w_0()
            .text_role(TextRole::Body)
            .child(bare_input(&self.input));
        let state = if self.error.is_some() {
            FieldState::Error
        } else {
            self.state
        };
        let leading = self.leading.map(IntoElement::into_any_element);
        let field = match self.variant {
            Variant::Inline => return text.into_any_element(),
            // No border at rest (fill only); focus/error lift it with a ring drawn by the
            // shadow, so nothing shifts the keyline. The action sits concentric.
            Variant::Filled => {
                let field = line(layout::ROW, leading)
                    .pr(px((layout::ROW - layout::CONTROL) / 2.))
                    .rounded(radius::MD)
                    .child(text)
                    .children(self.trailing);
                match state {
                    FieldState::Idle => field.bg(c.hover),
                    FieldState::Focused => field
                        .bg(c.raised)
                        .shadow(theme.overlay_shadow_with_ring(c.control)),
                    FieldState::Error => field
                        .bg(c.raised)
                        .shadow(theme.overlay_shadow_with_ring(c.danger)),
                }
                .into_any_element()
            }
            // The 1px border sits inside the box: subtract it so text stays on the keyline.
            Variant::Boxed => {
                let field = line(layout::ROW, leading)
                    .pl(px(layout::ROW_PAD - 1.))
                    .pr(px((layout::ROW - 2. - layout::BUTTON_SM) / 2.))
                    .bg(c.surface)
                    .border_1()
                    .border_color(c.border)
                    .rounded(radius::MD)
                    .child(text)
                    .children(self.trailing);
                match state {
                    FieldState::Idle => field,
                    FieldState::Focused => focus_ring(field, c.accent, c.focus_ring),
                    FieldState::Error => focus_ring(field, c.danger, c.danger.opacity(0.25)),
                }
                .into_any_element()
            }
        };
        let error = self.error.map(|message| {
            div()
                .pl(px(layout::TEXT))
                .child(Label::caption(message).tone(Tone::Danger))
                .with_animation(
                    "field-error",
                    motion::animation(Speed::Fast, Curve::Decelerate),
                    |el, d| el.opacity(d),
                )
        });
        v_flex()
            .gap(px(layout::STACK))
            .child(field)
            .children(error)
            .into_any_element()
    }
}
