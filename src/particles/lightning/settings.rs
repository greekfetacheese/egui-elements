//! [`LightningSettings`] — public knobs for the lightning effect plus a themed settings window.

use egui::{Color32, Context, DragValue, Slider, Ui};

use super::super::shared::{ParticleLayer, begin_body, settings_window};
use super::Lightning;
use super::effect::{
   DEFAULT_AMBIENT_INTERVAL_SECS, DEFAULT_BOLT_COUNT, DEFAULT_BRANCH_DEPTH, DEFAULT_COLOR,
   DEFAULT_DURATION_MS, DEFAULT_FLASH_INTENSITY, DEFAULT_JITTER, DEFAULT_THICKNESS,
};

/// User-facing knobs for [`Lightning`](super::Lightning).
///
/// The defaults are a cold white-blue bolt with one trunk, a shallow branch,
/// moderate jitter, a moderate full-area flash and a ~420 ms strike. The ambient
/// scheduler is off, so the effect is idle until the host strikes it.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct LightningSettings {
   /// Settings-window visibility. Default `false` (the example opens it).
   pub open: bool,
   /// Whether the effect is drawn at all.
   pub active: bool,
   /// Bolt and flash color.
   pub color: Color32,
   /// Number of bolts drawn per strike.
   pub bolt_count: usize,
   /// Branch recursion depth (`0` draws the trunk only).
   pub branch_depth: u32,
   /// Bright core stroke thickness in pixels.
   pub thickness: f32,
   /// Midpoint-displacement jitter as a fraction of segment length.
   pub jitter: f32,
   /// Peak alpha of the full-area flash in `0.0..=1.0`.
   pub flash_intensity: f32,
   /// Strike duration in milliseconds.
   pub duration_ms: f32,
   /// Ambient interval in seconds (`0.0` disables the scheduler).
   pub ambient_interval_secs: f32,
   /// Layer the effect is painted on.
   pub layer: ParticleLayer,
}

impl Default for LightningSettings {
   fn default() -> Self {
      Self {
         open: false,
         active: true,
         color: DEFAULT_COLOR,
         bolt_count: DEFAULT_BOLT_COUNT,
         branch_depth: DEFAULT_BRANCH_DEPTH,
         thickness: DEFAULT_THICKNESS,
         jitter: DEFAULT_JITTER,
         flash_intensity: DEFAULT_FLASH_INTENSITY,
         duration_ms: DEFAULT_DURATION_MS,
         ambient_interval_secs: DEFAULT_AMBIENT_INTERVAL_SECS,
         layer: ParticleLayer::Foreground,
      }
   }
}

impl LightningSettings {
   /// `id_source` the settings window's "Strike now" button queues a strike on.
   ///
   /// Construct the effect with this id
   /// (`Lightning::from_settings(LightningSettings::STRIKE_ID, &settings)`) so
   /// the button drives it instead of a second, invisible state.
   pub const STRIKE_ID: &'static str = "lightning";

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
      let resp = settings_window(ctx, "Lightning Settings", &mut open, |ui| {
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
      ui.heading("Bolt");

      ui.horizontal(|ui| {
         ui.label("Bolts:");
         ui.add(Slider::new(&mut self.bolt_count, 1..=8));
      });

      ui.horizontal(|ui| {
         ui.label("Branch Depth:");
         ui.add(Slider::new(&mut self.branch_depth, 0..=8))
            .on_hover_text("0 draws the trunk only; each step forks a shorter side branch");
      });

      ui.horizontal(|ui| {
         ui.label("Thickness (px):");
         ui.add(Slider::new(&mut self.thickness, 0.5..=12.0));
      });

      ui.horizontal(|ui| {
         ui.label("Jitter:");
         ui.add(Slider::new(&mut self.jitter, 0.0..=0.6))
            .on_hover_text("Midpoint displacement as a fraction of segment length");
      });

      ui.separator();
      ui.heading("Flash");

      ui.horizontal(|ui| {
         ui.label("Intensity:");
         ui.add(Slider::new(&mut self.flash_intensity, 0.0..=1.0));
      });

      ui.horizontal(|ui| {
         ui.label("Duration (ms):");
         ui.add(Slider::new(&mut self.duration_ms, 80.0..=2000.0));
      });

      if ui.button("Strike now").clicked() {
         Lightning::from_settings(Self::STRIKE_ID, self).strike(ui.ctx());
      }

      ui.separator();
      ui.heading("Ambient");

      ui.horizontal(|ui| {
         ui.label("Interval (s):");
         ui.add(
            DragValue::new(&mut self.ambient_interval_secs)
               .speed(0.1)
               .range(0.0..=120.0)
               .suffix(" s"),
         )
         .on_hover_text("0 disables the ambient scheduler");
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
