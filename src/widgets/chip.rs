//! Compact label for tags, filters, and statuses.
//!
//! A [`Chip`] sizes itself to its text and stays a pill at any length, unlike
//! [`Badge`](crate::widgets::Badge), whose circle grows with the label. The fill comes from
//! [`ThemeColors::tint`](crate::theme::ThemeColors::tint), so every [`ChipRole`] keeps AA ink
//! without per-theme tuning.
//!
//! [`Chip::bg`] and [`Chip::text_color`] replace either half of that pair when the palette is
//! not the colour you want.

use crate::theme::{Theme, ThemeColors};
use egui::{
   Color32, Response, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, Vec2, Widget,
   WidgetText, epaint::RectShape, pos2, vec2,
};

/// Semantic colour of a [`Chip`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChipRole {
   /// Muted grey for metadata that carries no severity.
   #[default]
   Neutral,
   /// The theme accent, for the primary tag.
   Accent,
   /// Informational tag.
   Info,
   /// Positive status.
   Success,
   /// Caution.
   Warning,
   /// Destructive or failed status.
   Error,
}

impl ChipRole {
   /// Palette colour this role reads from.
   pub fn color(self, colors: &ThemeColors) -> Color32 {
      match self {
         ChipRole::Neutral => colors.text_muted,
         ChipRole::Accent => colors.accent,
         ChipRole::Info => colors.info,
         ChipRole::Success => colors.success,
         ChipRole::Warning => colors.warning,
         ChipRole::Error => colors.error,
      }
   }
}

const DOT_DIAMETER: f32 = 6.0;
const DOT_GAP: f32 = 6.0;

/// Auto-width pill for one short label.
///
/// ```
/// # use egui::__run_test_ui;
/// # use egui::Color32;
/// # use egui_elements::widgets::{Chip, ChipRole};
/// # __run_test_ui(|ui| {
/// ui.add(Chip::new("Design").role(ChipRole::Info));
/// ui.add(Chip::new("Needs reply").role(ChipRole::Warning).dot(true));
/// ui.add(Chip::new("Archived").outline(true));
/// ui.add(
///    Chip::new("Pinned")
///       .bg(Color32::from_rgb(0x2d, 0x33, 0x3e))
///       .text_color(Color32::WHITE),
/// );
/// # });
/// ```
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
#[derive(Clone)]
pub struct Chip {
   text: WidgetText,
   role: ChipRole,
   bg: Option<Color32>,
   text_color: Option<Color32>,
   dot: bool,
   outline: bool,
   text_style: TextStyle,
   padding: Vec2,
   corner_radius: Option<f32>,
}

impl Chip {
   /// A neutral chip showing `text`.
   pub fn new(text: impl Into<WidgetText>) -> Self {
      Self {
         text: text.into(),
         role: ChipRole::Neutral,
         bg: None,
         text_color: None,
         dot: false,
         outline: false,
         text_style: TextStyle::Small,
         padding: vec2(8.0, 3.0),
         corner_radius: None,
      }
   }

   /// Fill and ink colour. Defaults to [`ChipRole::Neutral`].
   pub fn role(mut self, role: ChipRole) -> Self {
      self.role = role;
      self
   }

   /// Fill colour, replacing the tint the role would paint.
   ///
   /// The label ink stays the tint's unless [`Self::text_color`] replaces it too, so a custom
   /// fill usually needs a matching ink. Applies to an [`Self::outline`] chip as well, where it
   /// fills the pill instead of leaving it transparent.
   pub fn bg(mut self, bg: Color32) -> Self {
      self.bg = Some(bg);
      self
   }

   /// Label ink colour, replacing the tint's.
   ///
   /// Unchecked: the crate's contrast rules run on the tint, not on a colour you supply.
   pub fn text_color(mut self, text_color: Color32) -> Self {
      self.text_color = Some(text_color);
      self
   }

   /// Prefix a status dot in the role colour.
   pub fn dot(mut self, dot: bool) -> Self {
      self.dot = dot;
      self
   }

   /// Transparent fill, role-coloured border, theme text ink.
   pub fn outline(mut self, outline: bool) -> Self {
      self.outline = outline;
      self
   }

   /// Font the label falls back to when `text` carries no explicit size.
   pub fn text_style(mut self, text_style: TextStyle) -> Self {
      self.text_style = text_style;
      self
   }

   /// Outer padding; defaults to `(8, 3)`.
   pub fn padding(mut self, padding: Vec2) -> Self {
      self.padding = padding;
      self
   }

   /// Corner radius; the default is a pill (`height / 2`).
   pub fn corner_radius(mut self, radius: f32) -> Self {
      self.corner_radius = Some(radius);
      self
   }
}

impl Widget for Chip {
   fn ui(self, ui: &mut Ui) -> Response {
      let colors = Theme::colors_from_ctx(ui.ctx());
      let role_color = self.role.color(&colors);
      let galley = self.text.into_galley(
         ui,
         Some(TextWrapMode::Extend),
         f32::INFINITY,
         self.text_style,
      );
      let label = galley.text().to_owned();
      let text_size = galley.size();
      let dot_space = if self.dot {
         DOT_DIAMETER + DOT_GAP
      } else {
         0.0
      };
      let size = Vec2::new(
         text_size.x + dot_space + 2.0 * self.padding.x,
         text_size.y + 2.0 * self.padding.y,
      );
      let (rect, response) = ui.allocate_exact_size(size, Sense::hover());

      if ui.is_rect_visible(rect) {
         let corner = self.corner_radius.unwrap_or(size.y * 0.5).min(size.y * 0.5);
         let (fill, ink, stroke) = if self.outline {
            (
               Color32::TRANSPARENT,
               colors.text,
               Stroke::new(1.0, role_color),
            )
         } else {
            let (fill, ink) = colors.tint(role_color);
            (fill, ink, Stroke::NONE)
         };
         let fill = self.bg.unwrap_or(fill);
         let ink = self.text_color.unwrap_or(ink);
         ui.painter().add(RectShape::new(
            rect,
            corner,
            fill,
            stroke,
            StrokeKind::Inside,
         ));

         let mut left = rect.left() + self.padding.x;
         if self.dot {
            ui.painter().circle_filled(
               pos2(left + DOT_DIAMETER * 0.5, rect.center().y),
               DOT_DIAMETER * 0.5,
               role_color,
            );
            left += DOT_DIAMETER + DOT_GAP;
         }
         ui.painter().galley(
            pos2(left, rect.center().y - text_size.y * 0.5),
            galley,
            ink,
         );
      }

      response
         .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), &label));
      response
   }
}
