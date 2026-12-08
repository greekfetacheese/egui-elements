//! A themed radio sharing the checkbox's plate: same row, colours, shadow and clock.
//!
//! The plate, the palette roles and the toggle animation are [`Checkbox`](crate::widgets::Checkbox)'s;
//! only the outline (a circle) and the mark (a dot) differ. A group is every radio bound to the same
//! `&mut value`: selecting one sets it, clicking the selected one changes nothing, and the rest of the
//! group follows on the next frame.
//!
//! [`Radio::visuals`] and [`Radio::shadow`] take the same `ToggleVisuals` / `ToggleShadow` the checkbox
//! uses, and [`Radio::motion`] overrides the style's clock.

use super::{DEFAULT_SIZE, PlateGlyph, PlateShape, Row, ToggleShadow, ToggleVisuals};

use egui::{Response, Role, Ui, Vec2, Widget, WidgetInfo, WidgetText};

use crate::motion::Motion;
use crate::theme::Theme;

/// A radio button with an animated fill, dot and shadow.
///
/// Shares the checkbox's plate: the plate, colours, shadow and clock are the checkbox's
/// ([`.visuals(ToggleVisuals)`](Self::visuals), [`.shadow(ToggleShadow)`](Self::shadow),
/// [`.motion(Motion)`](Self::motion)); the outline is a circle and the mark is a dot. Clicking anywhere
/// in the row — plate or label — selects the value; a click reports [`Response::changed`]. Clicking the
/// selected radio reports no change and never clears the group.
///
/// ```no_run
/// # use egui::__run_test_ui;
/// # use egui_elements::widgets::Radio;
/// # __run_test_ui(|ui| {
/// #[derive(Clone, Copy, PartialEq)]
/// enum Mode {
///     Fast,
///     Secure,
/// }
/// let mut mode = Mode::Fast;
/// ui.add(Radio::new(&mut mode, Mode::Fast, "Fast"));
/// ui.add(Radio::new(&mut mode, Mode::Secure, "Secure"));
/// # });
/// ```
#[must_use = "Radios should be shown on a ui, e.g. `ui.add(Radio::new(&mut mode, Mode::Fast, \"Fast\"))`"]
pub struct Radio<'a, T> {
   selected: &'a mut T,
   value: T,
   text: Option<WidgetText>,
   size: Option<f32>,
   visuals: Option<ToggleVisuals>,
   shadow: Option<ToggleShadow>,
   motion: Option<Motion>,
}

impl<'a, T: PartialEq> Radio<'a, T> {
   /// A radio for `value` in the group behind `selected`, with a label.
   pub fn new(selected: &'a mut T, value: T, text: impl Into<WidgetText>) -> Self {
      Self {
         selected,
         value,
         text: Some(text.into()),
         size: None,
         visuals: None,
         shadow: None,
         motion: None,
      }
   }

   /// A radio without a label, for a table cell or a toolbar.
   pub fn without_text(selected: &'a mut T, value: T) -> Self {
      Self {
         text: None,
         ..Self::new(selected, value, "")
      }
   }

   /// Diameter of the plate in points. Default `18.0`; every other measurement is a ratio of it.
   pub fn size(mut self, size: f32) -> Self {
      self.size = Some(size);
      self
   }

   /// Replace the palette-derived colours.
   pub fn visuals(mut self, visuals: ToggleVisuals) -> Self {
      self.visuals = Some(visuals);
      self
   }

   /// Replace the palette-derived shadow; [`ToggleShadow::NONE`] turns the lift off.
   pub fn shadow(mut self, shadow: ToggleShadow) -> Self {
      self.shadow = Some(shadow);
      self
   }

   /// How the toggle animates. Defaults to [`Motion::from_ui`] (the style's `animation_time`);
   /// [`Motion::instant`] makes it snap.
   pub fn motion(mut self, motion: Motion) -> Self {
      self.motion = Some(motion);
      self
   }
}

impl<T: PartialEq> Widget for Radio<'_, T> {
   fn ui(self, ui: &mut Ui) -> Response {
      let Self {
         selected,
         value,
         text,
         size,
         visuals,
         shadow,
         motion,
      } = self;

      let size = size.unwrap_or(DEFAULT_SIZE);
      let colors = Theme::colors_from_ctx(ui.ctx());
      let visuals = visuals.unwrap_or_else(|| ToggleVisuals::from_theme(colors));
      let shadow = shadow.unwrap_or(visuals.shadow);
      let enabled = ui.is_enabled();
      let label = text.as_ref().map(|text| text.text().to_owned()).unwrap_or_default();
      let mut checked = *selected == value;

      let mut row = Row::new(ui, text, Vec2::splat(size));
      if row.response.clicked() && !checked {
         *selected = value;
         checked = true;
         row.response.mark_changed();
      }
      row.response
         .widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, checked, label.clone()));

      row.paint(
         checked,
         PlateShape::Circle,
         PlateGlyph::Dot,
         &visuals,
         shadow,
         motion,
      )
   }
}
