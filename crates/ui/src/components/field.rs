use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::v_flex;
use gpui_kit::*;

use super::{Icon, Label, Tone};
use crate::IconName;
use crate::theme::{
    TextRole, Theme, TypeScale as _, layout, line,
    motion::{self, Curve, Speed},
    radius,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Inline,
    Filled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldState {
    Idle,
    Focused,
    Error,
}

/// Text input on the list keylines. `filled`: a quiet line in the content flow (the
/// composer). `inline`: just the text, for places that draw their own surface (renaming a
/// row, the palette).
///
/// No frames: focus lifts the field (raised fill + the soft layer shadow, like the palette);
/// an error keeps that look and swaps the leading icon for the red alert, with the message
/// below. A coloured outline reads as a dated web form in this style.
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
    /// A quiet filled line in the content flow (the composer); lifts on focus.
    pub fn filled(input: &Entity<InputState>) -> Self {
        Self::with(input, Variant::Filled)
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
        // An error shows at the field as a shape and a colour, not as a frame.
        let leading = self
            .leading
            .map(|icon| match state {
                FieldState::Error => Icon::new(IconName::CircleAlert).tone(Tone::Danger),
                _ => icon,
            })
            .map(IntoElement::into_any_element);
        let field = match self.variant {
            Variant::Inline => return text.into_any_element(),
            // Fill only at rest; focus and error lift it (raised + the soft layer shadow,
            // which never shifts the keyline). The action sits concentric.
            Variant::Filled => {
                let field = line(layout::ROW, leading)
                    .pr(px((layout::ROW - layout::CONTROL) / 2.))
                    .rounded(radius::MD)
                    .child(text)
                    .children(self.trailing);
                match state {
                    FieldState::Idle => field.bg(c.hover),
                    FieldState::Focused | FieldState::Error => {
                        field.bg(c.raised).shadow(theme.overlay_shadow())
                    }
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
