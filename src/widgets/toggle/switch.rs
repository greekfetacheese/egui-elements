//! A themed switch: the checkbox's plate drawn as a track with a sliding knob.
//!
//! Geometry is the classic one: the track is 1.9 times its height with fully rounded ends, the knob is
//! 0.82 of the track height and sits 0.09 in from either end. Every measurement is a ratio of
//! [`Switch::size`], so one knob scales the whole control.
//!
//! The plate, palette roles and clock are the family's: off, the track is a `border` outline and the knob
//! takes [`ThemeColors::border`]; on, the track fills with [`ThemeColors::accent`] and the knob takes
//! [`ThemeColors::bg`], exactly like the checkbox's fill and its tick. The knob travels on the same clock,
//! so [`Switch::motion`] and [`ToggleVisuals::from_theme`] behave here as they do on a
//! [`Checkbox`](crate::widgets::Checkbox).
//!
//! ```no_run
//! # use egui::__run_test_ui;
//! # use egui_elements::widgets::Switch;
//! # __run_test_ui(|ui| {
//! let mut dark_mode = true;
//! if ui.add(Switch::new(&mut dark_mode, "Dark mode")).changed() {
//!     // ...
//! }
//! # });
//! ```
//!
//! [`ThemeColors::accent`]: crate::theme::ThemeColors::accent
//! [`ThemeColors::bg`]: crate::theme::ThemeColors::bg
//! [`ThemeColors::border`]: crate::theme::ThemeColors::border

use super::{DEFAULT_SIZE, PlateGlyph, PlateShape, Row, TRACK_RATIO, ToggleShadow, ToggleVisuals};

use egui::{Response, Role, Ui, Widget, WidgetInfo, WidgetText, vec2};

use crate::motion::Motion;
use crate::theme::Theme;

/// A switch with an animated track fill and a sliding knob.
///
/// Shares the toggle family's plate: the same colours ([`.visuals(ToggleVisuals)`](Self::visuals)), lift
/// ([`.shadow(ToggleShadow)`](Self::shadow)) and clock ([`.motion(Motion)`](Self::motion)); only the
/// outline (a pill) and the mark (a knob that slides end to end) differ. Clicking anywhere in the row -
/// track or label - toggles it; a click reports [`Response::changed`].
///
/// ```no_run
/// # use egui::__run_test_ui;
/// # use egui_elements::widgets::Switch;
/// # __run_test_ui(|ui| {
/// let mut wifi = false;
/// ui.add(Switch::without_text(&mut wifi));
/// # });
/// ```
#[must_use = "Switches should be shown on a ui, e.g. `ui.add(Switch::new(&mut flag, \"Wi-Fi\"))`"]
pub struct Switch<'a> {
   checked: &'a mut bool,
   text: Option<WidgetText>,
   size: Option<f32>,
   visuals: Option<ToggleVisuals>,
   shadow: Option<ToggleShadow>,
   motion: Option<Motion>,
}

impl<'a> Switch<'a> {
   /// A switch with a label.
   pub fn new(checked: &'a mut bool, text: impl Into<WidgetText>) -> Self {
      Self {
         checked,
         text: Some(text.into()),
         size: None,
         visuals: None,
         shadow: None,
         motion: None,
      }
   }

   /// A switch without a label, for a table cell or a toolbar.
   pub fn without_text(checked: &'a mut bool) -> Self {
      Self {
         text: None,
         ..Self::new(checked, "")
      }
   }

   /// Height of the track in points. Default `18.0`; the track is 1.9x wider and the knob 0.82x as tall,
   /// so every other measurement is a ratio of it.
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

   /// How the track fill and the knob animate. Defaults to [`Motion::from_ui`] (the style's
   /// `animation_time`); [`Motion::instant`] makes it snap.
   pub fn motion(mut self, motion: Motion) -> Self {
      self.motion = Some(motion);
      self
   }
}

impl Widget for Switch<'_> {
   fn ui(self, ui: &mut Ui) -> Response {
      let Self {
         checked,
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

      let mut row = Row::new(ui, text, vec2(size * TRACK_RATIO, size));
      if row.response.clicked() {
         *checked = !*checked;
         row.response.mark_changed();
      }
      row.response
         .widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *checked, label.clone()));

      row.paint(
         *checked,
         PlateShape::Circle,
         PlateGlyph::Knob,
         &visuals,
         shadow,
         motion,
      )
   }
}
