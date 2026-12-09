//! Light glow page for the unified demo (ported from `examples/light.rs`).
//! Sidebar → Light glow. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Interactive light demo for `egui-elements`: the [`Light`] effect driven by the
//! public [`LightSettings`] window.
//!

use eframe::egui::*;
use egui_elements::particles::{Light, LightSettings};
use egui_elements::theme::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct LightglowPage {
   pub(crate) theme: Theme,
   settings: LightSettings,
   show_settings: bool,
   draw_in_window: bool,
}

impl LightglowPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         settings: LightSettings {
            open: false,
            ..Default::default()
         },
         draw_in_window: false,
         show_settings: true,
      }
   }
}

impl LightglowPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical().id_salt("light_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
               ui.checkbox(&mut self.show_settings, "Light settings");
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
               RichText::new("This application demonstrates the radial glow effect widget.")
                  .size(self.theme.typography.normal)
                  .color(self.theme.colors.text),
            );

            ui.add_space(space.md);

            ui.label(
               RichText::new(
                  "Try moving the Settings window around to see how light particles interact with layers.",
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
         let mut light = Light::from_settings("light_demo", &self.settings);
         if self.draw_in_window {
            if let Some(rect) = win_rect {
               light = light.area(rect);
            }
         }
         light.show(ui); // `Ui` derefs to `Context` in egui 0.36 — keep the call style
      }
});
   }
}
