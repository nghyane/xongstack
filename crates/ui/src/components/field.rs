use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::v_flex;
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Glyph, Label, Tone};
use crate::IconName;
use crate::theme::{
    Palette, Surface as _, TypeScale as _, frame, layout, line,
    motion::{self, Curve, Speed},
    size,
};
use crate::tokens::surface::STROKE_WIDTH;

/// Visual state of a field. Focus and error only recolour the 1pt stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldState {
    Idle,
    Focused,
    Error,
}

/// The capsule input from the reference ("Dán link truyện…"): leading icon, text
/// input, optional trailing element, optional error message underneath.
#[derive(IntoElement)]
pub struct ComposerField {
    input: Entity<InputState>,
    icon: IconName,
    state: FieldState,
    trailing: Option<AnyElement>,
    error: Option<SharedString>,
}

impl ComposerField {
    pub fn new(input: &Entity<InputState>) -> Self {
        Self {
            input: input.clone(),
            icon: IconName::Plus,
            state: FieldState::Idle,
            trailing: None,
            error: None,
        }
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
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
    pub fn error(mut self, message: Option<SharedString>) -> Self {
        self.error = message;
        self
    }
}

impl RenderOnce for ComposerField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let h = size::INPUT;
        let state = if self.error.is_some() {
            FieldState::Error
        } else {
            self.state
        };
        let stroke = match state {
            FieldState::Idle => None,
            FieldState::Focused => Some(p.control),
            FieldState::Error => Some(p.accent),
        };
        let inner = h - 2. * STROKE_WIDTH;
        v_flex()
            .gap(px(layout::STACK))
            .child(
                frame(&p, px(h / 2.), stroke).child(
                    line(inner, Some(Glyph::new(self.icon).into_any_element()), false)
                        // A control inside a capsule sits concentric: same inset on all sides.
                        .pr(px((inner - layout::BUTTON) / 2.))
                        .raised_fill(&p, px(h / 2.))
                        .child(
                            div().flex_1().t_body().child(
                                Input::new(&self.input)
                                    .appearance(false)
                                    // gpui-component pads the text by 10px; the line
                                    // primitive already places it on the text keyline.
                                    .px(px(0.)),
                            ),
                        )
                        .children(self.trailing),
                ),
            )
            .when_some(self.error, |el, message| {
                el.child(
                    div()
                        .pl(px(layout::TEXT + STROKE_WIDTH))
                        .child(Label::caption(message).tone(Tone::Accent))
                        .with_animation(
                            "field-error",
                            motion::animation(Speed::Fast, Curve::Decelerate),
                            |el, d| el.opacity(d),
                        ),
                )
            })
    }
}
