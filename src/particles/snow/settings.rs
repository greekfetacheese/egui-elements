//! [`SnowSettings`] — public knobs for the snow effect plus a themed settings window.

use egui::{Color32, Context, Slider, Ui, Vec2};

use super::super::shared::{ParticleLayer, begin_body, settings_window};

/// User-facing knobs for [`Snow`](super::Snow).
///
/// The defaults match the upstream `egui-snow` demo, so
/// `Snow::from_settings("snow", &SnowSettings::default())` reproduces the
/// upstream look.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct SnowSettings {
   /// Settings-window visibility. Default `false` (the example opens it).
   pub open: bool,
   /// Whether the effect is drawn at all.
   pub active: bool,
   /// Snowflake color.
   pub color: Color32,
   /// Number of snowflakes.
   pub density: usize,
   /// Minimum snowflake size in pixels.
   pub size_min: f32,
   /// Maximum snowflake size in pixels.
   pub size_max: f32,
   /// Minimum fall speed in pixels per second.
   pub speed_min: f32,
   /// Maximum fall speed in pixels per second.
   pub speed_max: f32,
   /// Global wind vector (x = horizontal, y = vertical).
   pub wind: Vec2,
   /// Layer the effect is painted on.
   pub layer: ParticleLayer,
}

impl Default for SnowSettings {
   fn default() -> Self {
      Self {
         open: false,
         active: true,
         color: Color32::from_white_alpha(200),
         density: 400,
         size_min: 0.3,
         size_max: 1.0,
         speed_min: 40.0,
         speed_max: 120.0,
         wind: Vec2::ZERO,
         layer: ParticleLayer::Foreground,
      }
   }
}

impl SnowSettings {
   /// Knobs back to defaults; `open` is preserved (a reset must not close the window).
   pub fn reset(&mut self) {
      let open = self.open;
      *self = Self::default();
      self.open = open;
   }

   /// Themed floating settings window; returns the window's outer `Response` when open.
   ///
   /// Window chrome plus a vertical scroll area around [`Self::body_ui`], so a
   /// viewport shorter than the controls scrolls instead of clipping them.
   pub fn show_window(&mut self, ctx: &Context) -> Option<egui::Response> {
      // Local copy — `settings_window` borrows `open` while the body borrows `self`.
      let mut open = self.open;
      let resp = settings_window(ctx, "Snow Settings", &mut open, |ui| {
         self.body_ui(ui)
      });
      self.open = open;
      resp
   }

   /// Draw the settings controls into `ui` — no window chrome.
   ///
   /// Render them in your own container (`egui::Window`, `SidePanel`, `ScrollArea`, …)
   /// instead of using [`Self::show_window`]. If that container can be shorter than the
   /// controls, wrap it in an `egui::ScrollArea`.
   pub fn body_ui(&mut self, ui: &mut Ui) {
      let theme = begin_body(ui);

      ui.heading("General");
      ui.checkbox(&mut self.active, "Effect Active");
      ui.horizontal(|ui| {
         ui.label("Color:");
         ui.color_edit_button_srgba(&mut self.color);
      });

      ui.separator();
      ui.heading("Particles");

      ui.horizontal(|ui| {
         ui.label("Density (Count):");
         ui.add(Slider::new(&mut self.density, 0..=20000).logarithmic(true));
      });

      ui.horizontal(|ui| {
         ui.label("Size (px):");
         ui.add(
            egui::DragValue::new(&mut self.size_min)
               .speed(0.1)
               .range(0.1..=20.0)
               .prefix("Min: "),
         );
         ui.add(
            egui::DragValue::new(&mut self.size_max)
               .speed(0.1)
               .range(0.1..=20.0)
               .prefix("Max: "),
         );
      });
      // Ensure min does not exceed max
      if self.size_min > self.size_max {
         self.size_min = self.size_max;
      }

      ui.separator();
      ui.heading("Physics");

      ui.horizontal(|ui| {
         ui.label("Fall Speed (px/s):");
         ui.add(
            egui::DragValue::new(&mut self.speed_min)
               .speed(1.0)
               .range(0.0..=500.0)
               .prefix("Min: "),
         );
         ui.add(
            egui::DragValue::new(&mut self.speed_max)
               .speed(1.0)
               .range(0.0..=500.0)
               .prefix("Max: "),
         );
      });
      if self.speed_min > self.speed_max {
         self.speed_min = self.speed_max;
      }

      ui.label("Wind Vector:");
      ui.horizontal(|ui| {
         ui.add(Slider::new(&mut self.wind.x, -200.0..=200.0).text("Horizontal"));
      });
      ui.horizontal(|ui| {
         ui.add(Slider::new(&mut self.wind.y, -100.0..=100.0).text("Vertical"));
      });

      ui.separator();
      ui.heading("Rendering");
      ui.horizontal(|ui| {
         ui.label("Layer:");
         ui.selectable_value(
            &mut self.layer,
            ParticleLayer::Background,
            ParticleLayer::Background.to_str(),
         )
         .on_hover_text("Behind everything (Order::Background)");
         ui.selectable_value(
            &mut self.layer,
            ParticleLayer::Foreground,
            ParticleLayer::Foreground.to_str(),
         )
         .on_hover_text("In front of windows (Order::Foreground)");
         ui.selectable_value(
            &mut self.layer,
            ParticleLayer::Top,
            ParticleLayer::Top.to_str(),
         )
         .on_hover_text("On top of everything including debug/tooltips (Order::Debug)");
      });

      ui.add_space(theme.spacing.sm);
      if ui.button("Reset Defaults").clicked() {
         self.reset();
      }
   }
}
