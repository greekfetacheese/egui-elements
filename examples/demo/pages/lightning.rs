//! Lightning page for the unified demo (ported from `examples/lightning.rs`).
//! Sidebar → Lightning. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Interactive lightning demo for `egui-elements`: the [`Lightning`] effect
//! driven by the public [`LightningSettings`] window.
//!

use eframe::egui::*;
use egui_elements::particles::{Lightning, LightningSettings};
use egui_elements::theme::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct LightningPage {
   pub(crate) theme: Theme,
   settings: LightningSettings,
   show_settings: bool,
   draw_in_window: bool,
}

impl LightningPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         settings: LightningSettings {
            open: false,
            ..Default::default()
         },
         draw_in_window: false,
         show_settings: true,
      }
   }
}

impl LightningPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical().id_salt("lightning_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
               ui.checkbox(&mut self.show_settings, "Lightning settings");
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
               RichText::new("Episodic lightning for egui.")
                  .size(self.theme.typography.large)
                  .color(self.theme.colors.text),
            );
            ui.label(
               RichText::new("A jagged bolt with a full-area flash, on a layer above the app.")
                  .size(self.theme.typography.normal)
                  .color(self.theme.colors.text),
            );

            ui.add_space(space.md);

            ui.label(
               RichText::new(
                  "Strike it yourself, or set an ambient interval in the settings window and let it fire on its own.",
               )
               .size(self.theme.typography.normal)
               .color(self.theme.colors.text_muted),
            );

            ui.add_space(space.md);
            if ui.button("Strike now").clicked() {
               Lightning::from_settings(LightningSettings::STRIKE_ID, &self.settings).strike(ui.ctx());
            }
            ui.checkbox(&mut self.draw_in_window, "Draw in this window only");



      let win_rect = self.settings.show_window(ui.ctx()).map(|r| r.rect);


      if self.settings.active {
         let mut lightning = Lightning::from_settings(LightningSettings::STRIKE_ID, &self.settings);
         if self.draw_in_window {
            if let Some(rect) = win_rect {
               lightning = lightning.area(rect);
            }
         }
         lightning.show(ui); // `Ui` derefs to `Context` in egui 0.36 — keep the call style
      }
});
   }
}
