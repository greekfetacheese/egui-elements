//! Indicator page for the unified demo (ported from `examples/indicator.rs`).
//! Sidebar → Indicator. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Indicator proof: the three states on the size ladder and the badge's pulse
//! loop behind them, with the loop's knobs live.
//!

use eframe::egui::*;
use egui_elements::widgets::{BadgePulse, Frame as Card, Indicator, IndicatorState};
use egui_elements::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct IndicatorPage {
   pub(crate) theme: Theme,
   pulse_period: f32,
   pulse_scale: f32,
   pulse_alpha: f32,
   reduce_motion: bool,
}

impl IndicatorPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         pulse_period: 1.5,
         pulse_scale: 1.9,
         pulse_alpha: 0.5,
         reduce_motion: false,
      }
   }

   fn pulse(&self) -> Option<BadgePulse> {
      if self.reduce_motion {
         None
      } else {
         Some(
            BadgePulse::new()
               .period(self.pulse_period)
               .scale(self.pulse_scale)
               .alpha(self.pulse_alpha),
         )
      }
   }

   /// The size ladder: every size is a ratio of `.size()`, so the glow, the ring
   /// stroke and the bar scale with the light.
   fn states_card(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;
      let colors = self.theme.colors;
      let normal = self.theme.typography.normal;

      Card::new()
         .fill(colors.widget_bg)
         .corner_radius(CornerRadius::same(12))
         .inner_margin(space.margin(space.xl))
         .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space.sm;

            ui.label(RichText::new("States").size(normal).color(colors.text).strong());

            ui.add_space(space.md);

            for state in [
               IndicatorState::On,
               IndicatorState::Connecting,
               IndicatorState::Off,
            ] {
               ui.horizontal(|ui| {
                  ui.spacing_mut().item_spacing.x = space.md;

                  ui.label(
                     RichText::new(match state {
                        IndicatorState::On => "On",
                        IndicatorState::Connecting => "Connecting",
                        IndicatorState::Off => "Off",
                     })
                     .size(normal)
                     .color(colors.text_muted),
                  );

                  for size in [10.0, 14.0, 20.0, 28.0] {
                     ui.add(Indicator::new(state).size(size));
                  }
               });
            }

            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.md;

               ui.label(RichText::new("Ring").size(normal).color(colors.text_muted));

               for size in [14.0, 20.0, 28.0] {
                  ui.add(
                     Indicator::new(IndicatorState::On)
                        .size(size)
                        .ring(Stroke::new(2.0, colors.bg)),
                  );
               }
            });

            ui.add_space(space.sm);

            ui.label(
               RichText::new(
                  "A light reads at 10 pt; the ring's stroke and the Off bar scale with it.",
               )
               .size(self.theme.typography.small)
               .color(colors.text_muted),
            );
         });
   }

   /// The badge's loop, reused verbatim: a copy of the light grows and fades behind it.
   fn pulse_card(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;
      let colors = self.theme.colors;
      let normal = self.theme.typography.normal;
      let pulse = self.pulse();

      Card::new()
         .fill(colors.widget_bg)
         .corner_radius(CornerRadius::same(12))
         .inner_margin(space.margin(space.xl))
         .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space.sm;

            ui.label(RichText::new("Pulse (BadgePulse)").size(normal).color(colors.text).strong());

            ui.add_space(space.md);

            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.xl;

               for state in [
                  IndicatorState::On,
                  IndicatorState::Connecting,
                  IndicatorState::Off,
               ] {
                  let mut indicator = Indicator::new(state).size(16.0);
                  if let Some(pulse) = pulse {
                     indicator = indicator.pulse(pulse);
                  }
                  ui.add(indicator);
               }

               ui.add_space(space.md);

               // Three lights, three phases: the phase comes from each widget's id, so
               // siblings do not beat in lockstep.
               for _ in 0..3 {
                  let mut indicator = Indicator::new(IndicatorState::On).size(12.0);
                  if let Some(pulse) = pulse {
                     indicator = indicator.pulse(pulse);
                  }
                  ui.add(indicator);
               }
            });

            ui.add_space(space.lg);

            ui.add(
               Slider::new(&mut self.pulse_period, 0.6..=3.0)
                  .text("period (s)")
                  .fixed_decimals(2),
            );
            ui.add(
               Slider::new(&mut self.pulse_scale, 1.2..=3.0)
                  .text("scale (x d)")
                  .fixed_decimals(2),
            );
            ui.add(Slider::new(&mut self.pulse_alpha, 0.1..=1.0).text("alpha").fixed_decimals(2));
            ui.add(Checkbox::new(
               &mut self.reduce_motion,
               "Reduce motion",
            ));
         });
   }
}

impl IndicatorPage {
   pub fn show(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;

      let _bg = self.theme.colors.bg;

      ui.spacing_mut().item_spacing = vec2(space.lg, space.lg);
      ui.spacing_mut().button_padding = self.theme.button_padding;

      ScrollArea::vertical().show(ui, |ui| {
         ui.spacing_mut().item_spacing = vec2(space.lg, space.lg);
         self.states_card(ui);
         self.pulse_card(ui);
      });
   }
}
