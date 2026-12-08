//! A themed checkbox whose fill, border, tick and shadow animate on toggle.
//!
//! Geometry follows the reference checkbox — a 16 px box with a 0.17 corner radius, a 1 pt border and a
//! 3-point tick with round ends — expressed as **ratios of the box**, so one [`Checkbox::size`] scales
//! everything downstream of it.
//!
//! Every colour derives from one palette: the checked fill is [`ThemeColors::accent`], the tick is
//! [`ThemeColors::bg`], and the idle box is [`ThemeColors::border`] over a transparent fill, so the widget
//! reads correctly on `bg`, `frame1` and `window` without a per-surface palette.
//! [`Checkbox::visuals`] replaces them for one widget; start from [`CheckboxVisuals::from_theme`] to keep the
//! rest.
//!
//! The toggle is one clock: fill, border and the shadow's alpha all follow `t`, and the tick pops in with a
//! slight overshoot. The duration is the installed style's `animation_time`, like every other widget;
//! [`Checkbox::motion`] overrides it.
//!
//! ```no_run
//! # use egui::__run_test_ui;
//! # use egui_elements::widgets::Checkbox;
//! # __run_test_ui(|ui| {
//! let mut two_factor = true;
//! if ui.add(Checkbox::new(&mut two_factor, "SMS verification")).changed() {
//!     // …
//! }
//! # });
//! ```
//!
//! [`ThemeColors::accent`]: crate::theme::ThemeColors::accent
//! [`ThemeColors::bg`]: crate::theme::ThemeColors::bg
//! [`ThemeColors::border`]: crate::theme::ThemeColors::border

use super::{DEFAULT_SIZE, PlateGlyph, PlateShape, Row, ToggleVisuals};
pub use super::{ToggleShadow as CheckboxShadow, ToggleVisuals as CheckboxVisuals};

use egui::{Response, Role, Ui, Vec2, Widget, WidgetInfo, WidgetText};

use crate::motion::Motion;
use crate::theme::Theme;

/// Corner radius as a fraction of the box size.
const RADIUS_RATIO: f32 = 0.17;

/// A checkbox with an animated fill, tick and shadow.
///
/// Reads [`ThemeColors`](crate::theme::ThemeColors) from the installed [`Theme`] unless you pass
/// [`.visuals(...)`](Self::visuals). Clicking anywhere in the row — box or label — toggles it; a click
/// reports [`Response::changed`].
///
/// ```
/// # use egui::__run_test_ui;
/// # use egui_elements::widgets::Checkbox;
/// # __run_test_ui(|ui| {
/// let mut triage = false;
/// ui.add(Checkbox::without_text(&mut triage));
/// # });
/// ```
#[must_use = "Checkboxes should be shown on a ui, e.g. `ui.add(Checkbox::new(&mut flag, \"Label\"))`"]
pub struct Checkbox<'a> {
   checked: &'a mut bool,
   text: Option<WidgetText>,
   name: Option<String>,
   size: Option<f32>,
   visuals: Option<CheckboxVisuals>,
   shadow: Option<CheckboxShadow>,
   motion: Option<Motion>,
}

impl<'a> Checkbox<'a> {
   /// A checkbox with a label.
   pub fn new(checked: &'a mut bool, text: impl Into<WidgetText>) -> Self {
      Self {
         checked,
         text: Some(text.into()),
         name: None,
         size: None,
         visuals: None,
         shadow: None,
         motion: None,
      }
   }

   /// A checkbox without a label, for a table cell or a toolbar.
   ///
   /// The box reaches assistive technology unnamed; [`name`](Self::name) supplies the words.
   pub fn without_text(checked: &'a mut bool) -> Self {
      Self {
         text: None,
         ..Self::new(checked, "")
      }
   }

   /// The accessible name of a checkbox drawn without text. Default: none.
   ///
   /// A visible text always wins: this names the box-only form, which would otherwise reach
   /// assistive technology unnamed. A checkbox with neither a text nor a name stays unnamed.
   pub fn name(mut self, name: impl Into<String>) -> Self {
      self.name = Some(name.into());
      self
   }

   /// Side of the box in points. Default `18.0`; every other measurement is a ratio of it.
   pub fn size(mut self, size: f32) -> Self {
      self.size = Some(size);
      self
   }

   /// Replace the palette-derived colours.
   pub fn visuals(mut self, visuals: CheckboxVisuals) -> Self {
      self.visuals = Some(visuals);
      self
   }

   /// Replace the palette-derived shadow; [`CheckboxShadow::NONE`] turns the lift off.
   pub fn shadow(mut self, shadow: CheckboxShadow) -> Self {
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

impl Widget for Checkbox<'_> {
   fn ui(self, ui: &mut Ui) -> Response {
      let Checkbox {
         checked,
         text,
         name,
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
      // A visible text wins: the name is only there for the box-only form, which has none.
      let label = text.as_ref().map(|text| text.text().to_owned()).or(name).unwrap_or_default();

      let mut row = Row::new(ui, text, Vec2::splat(size));
      if row.response.clicked() {
         *checked = !*checked;
         row.response.mark_changed();
      }
      row.response
         .widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, *checked, label.clone()));

      row.paint(
         *checked,
         PlateShape::Rounded {
            ratio: RADIUS_RATIO,
         },
         PlateGlyph::Tick,
         &visuals,
         shadow,
         motion,
      )
   }
}
