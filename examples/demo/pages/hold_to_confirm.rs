//! Hold to confirm page for the unified demo (ported from `examples/hold_to_confirm.rs`).
//! Sidebar → Hold to confirm. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Interactive hold-to-confirm demo for `egui-elements`: [`Button::hold_settings`]
//! with a configurable progress fill and a [`HoldSettings`] completion flourish.
//!

use eframe::egui::*;
use egui_elements::theme::{Theme, ThemeKind};
use egui_elements::widgets::{Button, HoldSettings};

/// Uniform button size, so the two hold buttons and the plain one line up.
const BUTTON_SIZE: Vec2 = Vec2::new(250.0, 45.0);

#[allow(dead_code)]
pub struct HoldtoconfirmPage {
   pub(crate) theme: Theme,
   settings: HoldSettings,
   show_settings: bool,
   confirmed: u32,
   normal_clicks: u32,
}

impl HoldtoconfirmPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         settings: HoldSettings {
            open: false,
            ..Default::default()
         },
         confirmed: 0,
         show_settings: true,
         normal_clicks: 0,
      }
   }
}

impl HoldtoconfirmPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical()
         .id_salt("hold_to_confirm_scroll")
         .auto_shrink([false, false])
         .show(ui, |ui| {
            ui.horizontal(|ui| {
               ui.checkbox(&mut self.show_settings, "Hold settings");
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
               RichText::new("Hold to confirm")
                  .size(self.theme.typography.large)
                  .color(self.theme.colors.text),
            );
            ui.label(
               RichText::new(
                  "clicked() only reports once the sweep fills; a plain click never confirms. \
                   Both buttons share the settings window.",
               )
               .size(self.theme.typography.normal)
               .color(self.theme.colors.text_muted),
            );

            ui.add_space(space.md);

            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.md;

               if ui
                  .add(
                     Button::new("Hold to delete")
                        .hold_settings(&self.settings)
                        .min_size(BUTTON_SIZE),
                  )
                  .clicked()
               {
                  self.confirmed += 1;
               }

               if ui
                  .add(
                     Button::new("Hold to strike")
                        .hold_settings(&self.settings)
                        .min_size(BUTTON_SIZE),
                  )
                  .clicked()
               {
                  self.confirmed += 1;
               }
            });

            ui.add_space(space.md);
            ui.label(
               RichText::new(format!("Confirmed actions: {}", self.confirmed))
                  .size(self.theme.typography.normal)
                  .color(self.theme.colors.success),
            );

            ui.add_space(space.xl);
            ui.label(
               RichText::new("An ordinary button, for comparison")
                  .size(self.theme.typography.normal)
                  .color(self.theme.colors.text_muted),
            );
            if ui.add(Button::new("Normal button").min_size(BUTTON_SIZE)).clicked() {
               self.normal_clicks += 1;
            }
            ui.label(
               RichText::new(format!("Normal clicks: {}", self.normal_clicks))
                  .size(self.theme.typography.normal)
                  .color(self.theme.colors.text),
            );

            self.settings.show_window(ui.ctx());
         });
   }
}
