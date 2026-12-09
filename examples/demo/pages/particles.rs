//! Particles (snow) page for the unified demo (ported from `examples/particles.rs`).
//! Sidebar → Particles (snow). Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Interactive snow demo for `egui-elements`: the [`Snow`] effect driven by the
//! public [`SnowSettings`] window.
//!

use eframe::egui::*;
use egui_elements::particles::{Snow, SnowSettings};
use egui_elements::theme::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct ParticlessnowPage {
   pub(crate) theme: Theme,
   settings: SnowSettings,
   show_settings: bool,
   draw_in_window: bool,
}

impl ParticlessnowPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         settings: SnowSettings {
            open: false,
            ..Default::default()
         },
         draw_in_window: false,
         show_settings: true,
      }
   }
}

impl ParticlessnowPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical().id_salt("particles_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
               ui.checkbox(&mut self.show_settings, "Snow settings");
               if ui.button("Toggle settings window").clicked() {
                  self.settings.open = !self.settings.open;
               }
            });
            if self.show_settings {
               self.settings.body_ui(ui);
               ui.separator();
            }

      let space = self.theme.spacing;


      let _bg = self.theme.colors.bg;

            ui.spacing_mut().item_spacing.y = space.md;

            ui.label(
               RichText::new("High performance particle system for egui.")
                  .size(self.theme.typography.large)
                  .color(self.theme.colors.text),
            );
            ui.label(
               RichText::new("This application demonstrates the snowfall effect widget.")
                  .size(self.theme.typography.normal)
                  .color(self.theme.colors.text),
            );

            ui.add_space(space.md);

            ui.label(
               RichText::new(
                  "Try moving the Settings window around to see how snow particles interact with layers.",
               )
               .size(self.theme.typography.normal)
               .color(self.theme.colors.text_muted),
            );
            ui.label(
               RichText::new("Content inside the CentralPanel is usually on the Background layer.")
                  .size(self.theme.typography.small)
                  .color(self.theme.colors.text_muted),
            );

            ui.add_space(space.md);
            ui.checkbox(&mut self.draw_in_window, "Draw in this window only");



      let win_rect = self.settings.show_window(ui.ctx()).map(|r| r.rect);


      if self.settings.active {
         let mut snow = Snow::from_settings("particles_demo", &self.settings);
         if self.draw_in_window {
            if let Some(rect) = win_rect {
               snow = snow.area(rect);
            }
         }
         snow.show(ui); // `Ui` derefs to `Context` in egui 0.36 — keep the upstream call style
      }
});
   }
}
