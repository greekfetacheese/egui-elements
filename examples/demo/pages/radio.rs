//! Radio page for the unified demo (ported from `examples/radio.rs`).
//! Sidebar → Radio. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Radio proof: the reference's settings card, the live knobs (size, duration, shadow, reduce motion),
//! a size ladder and a colour override on a filled surface.
//!
//! Two independent groups prove the group semantics: each radio is bound to the same `&mut value` as its
//! siblings, so selecting one clears the rest.
//!

use eframe::egui::*;
use egui_elements::motion::Motion;
use egui_elements::widgets::{Frame as Card, Radio, ToggleShadow, ToggleVisuals};
use egui_elements::{Theme, ThemeKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Flavor {
   Sms,
   Authenticator,
   Hardware,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Backup {
   Cloud,
   Local,
   None,
}

#[allow(dead_code)]
pub struct RadioPage {
   pub(crate) theme: Theme,
   size: f32,
   duration: f32,
   shadow: bool,
   reduce_motion: bool,
   channel: Flavor,
   backup: Backup,
   /// One group of one per size in the ladder, so each sample keeps its own idle/selected state.
   ladder: [Flavor; 5],
}

impl RadioPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);
      // The widget reads the style's clock; the slider opens on the value it really uses.
      let duration = theme.style().animation_time;

      Self {
         theme,
         size: 18.0,
         duration,
         shadow: true,
         reduce_motion: false,
         channel: Flavor::Sms,
         backup: Backup::Cloud,
         ladder: [
            Flavor::Sms,
            Flavor::Authenticator,
            Flavor::Hardware,
            Flavor::Sms,
            Flavor::Authenticator,
         ],
      }
   }

   fn motion(&self) -> Motion {
      if self.reduce_motion {
         Motion::instant()
      } else {
         Motion::new(self.duration)
      }
   }

   fn lift(&self) -> ToggleShadow {
      if self.shadow {
         ToggleShadow::derived()
      } else {
         ToggleShadow::NONE
      }
   }

   /// The reference's settings card: heading, subtitle, rules and two independent radio groups.
   fn settings_card(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;
      let colors = self.theme.colors;
      let normal = self.theme.typography.normal;
      let heading = self.theme.typography.large;
      let motion = self.motion();
      let lift = self.lift();
      let size = self.size;

      Card::new()
         .fill(colors.widget_bg)
         .corner_radius(CornerRadius::same(12))
         .inner_margin(space.margin(space.xl))
         .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space.sm;

            ui.label(
               RichText::new("Authentication settings")
                  .size(heading)
                  .color(colors.text)
                  .strong(),
            );
            ui.label(
               RichText::new("Edit your preferences for authentication settings.")
                  .size(normal)
                  .color(colors.text_muted),
            );

            ui.add_space(space.xs);
            ui.separator();
            ui.add_space(space.xs);

            ui.label(
               RichText::new("Two-factor authentication")
                  .size(normal)
                  .color(colors.text)
                  .strong(),
            );

            ui.add(
               Radio::new(
                  &mut self.channel,
                  Flavor::Sms,
                  RichText::new("SMS verification").size(normal).color(colors.text),
               )
               .size(size)
               .motion(motion)
               .shadow(lift),
            );
            ui.add(
               Radio::new(
                  &mut self.channel,
                  Flavor::Authenticator,
                  RichText::new("Authenticator app").size(normal).color(colors.text),
               )
               .size(size)
               .motion(motion)
               .shadow(lift),
            );
            ui.add(
               Radio::new(
                  &mut self.channel,
                  Flavor::Hardware,
                  RichText::new("Hardware key").size(normal).color(colors.text),
               )
               .size(size)
               .motion(motion)
               .shadow(lift),
            );

            ui.add_space(space.xs);
            ui.separator();
            ui.add_space(space.xs);

            ui.label(RichText::new("Backup codes").size(normal).color(colors.text).strong());
            ui.label(
               RichText::new(
                  "A second, independent group: it shares the palette and clock, not the value.",
               )
               .size(normal)
               .color(colors.text_muted),
            );
            ui.add(
               Radio::new(
                  &mut self.backup,
                  Backup::Cloud,
                  RichText::new("Cloud sync").size(normal).color(colors.text),
               )
               .size(size)
               .motion(motion)
               .shadow(lift),
            );
            ui.add(
               Radio::new(
                  &mut self.backup,
                  Backup::Local,
                  RichText::new("Local file").size(normal).color(colors.text),
               )
               .size(size)
               .motion(motion)
               .shadow(lift),
            );
            ui.add_enabled(
               false,
               Radio::new(
                  &mut self.backup,
                  Backup::None,
                  RichText::new("None (disabled)").size(normal).color(colors.text),
               )
               .size(size)
               .motion(motion),
            );
         });
   }

   /// Knobs, the size ladder and the colour override on a filled surface.
   fn proof_card(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;
      let colors = self.theme.colors;
      let normal = self.theme.typography.normal;
      let motion = self.motion();
      let lift = self.lift();
      let size = self.size;

      Card::new()
         .fill(colors.widget_bg)
         .corner_radius(CornerRadius::same(12))
         .inner_margin(space.margin(space.lg))
         .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space.sm;
            ui.spacing_mut().slider_width = 260.0;

            ui.add(Slider::new(&mut self.size, 12.0..=40.0).text("size"));
            ui.add(Slider::new(&mut self.duration, 0.05..=1.0).text("duration (s)"));
            ui.checkbox(
               &mut self.shadow,
               RichText::new("shadow").size(normal).color(colors.text),
            );
            ui.checkbox(
               &mut self.reduce_motion,
               RichText::new("reduce motion").size(normal).color(colors.text),
            );
            ui.label(
               RichText::new(format!(
                  "state.animation_time = {:.3} s · slider = {:.3} s",
                  self.theme.style().animation_time,
                  self.duration
               ))
               .size(normal)
               .color(colors.text_muted),
            );

            ui.add_space(space.sm);
            ui.label(RichText::new("Size ladder").size(normal).color(colors.text).strong());
            ui.horizontal_wrapped(|ui| {
               ui.spacing_mut().item_spacing.x = space.lg;
               for (index, sample) in [12.0, 18.0, 24.0, 32.0, 40.0].into_iter().enumerate() {
                  ui.add(
                     Radio::without_text(&mut self.ladder[index], Flavor::Sms)
                        .size(sample)
                        .motion(motion)
                        .shadow(lift),
                  );
               }
            });

            ui.add_space(space.sm);
            ui.label(RichText::new("On a filled surface").size(normal).color(colors.text).strong());
            let on_accent = ToggleVisuals {
               bg_hover: colors.accent.gamma_multiply(0.85),
               bg_checked: colors.bg,
               border: colors.bg,
               border_hover: colors.bg,
               border_checked: colors.bg,
               mark: colors.accent,
               shadow: ToggleShadow::new(colors.bg),
               ..ToggleVisuals::from_theme(colors)
            };
            Card::new()
               .fill(colors.accent)
               .corner_radius(CornerRadius::same(10))
               .inner_margin(space.margin(space.md))
               .show(ui, |ui| {
                  ui.add(
                     Radio::new(
                        &mut self.channel,
                        Flavor::Sms,
                        RichText::new("Readable on an accent fill").size(normal).color(colors.bg),
                     )
                     .size(size)
                     .visuals(on_accent)
                     .motion(motion),
                  );
               });
         });
   }
}

impl RadioPage {
   pub fn show(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;

      let _bg = self.theme.colors.bg;

      ui.spacing_mut().item_spacing.y = space.md;
      ScrollArea::vertical().show(ui, |ui| {
         ui.spacing_mut().item_spacing.y = space.lg;
         self.settings_card(ui);
         self.proof_card(ui);
      });
   }
}
