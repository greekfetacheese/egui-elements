//! Custom window frame: the native OS chrome is off, and [`window_frame`] draws the
//! title bar, the three window controls and the eight resize grips from the installed
//! [`Theme`].
//!
//! Switch the palette in the body — the chrome repaints with it. Open the modal — the
//! window controls stay clickable while the page behind them does not.
//!
//! Run with: `cargo run --example window_frame`

use eframe::egui::*;
use egui_elements::utils;
use egui_elements::widgets::{Button, Modal};
use egui_elements::{Theme, ThemeKind, window_frame};

fn main() -> eframe::Result {
   let options = eframe::NativeOptions {
      viewport: ViewportBuilder::default()
         .with_title("egui-elements window_frame")
         .with_inner_size([760.0, 480.0])
         .with_min_inner_size([460.0, 320.0])
         // Rounded corners need a transparent surface, and dropping the OS chrome is
         // the whole point of the example.
         .with_transparent(true)
         .with_resizable(true)
         .with_decorations(false),
      ..Default::default()
   };

   eframe::run_native(
      "egui-elements window_frame",
      options,
      Box::new(|cc| Ok(Box::new(FrameApp::new(cc)))),
   )
}

struct FrameApp {
   theme: Theme,
   modal_open: bool,
}

impl FrameApp {
   fn new(cc: &eframe::CreationContext<'_>) -> Self {
      let mut theme = Theme::new(ThemeKind::TokyoNight);
      theme.install(&cc.egui_ctx);

      Self {
         theme,
         modal_open: false,
      }
   }

   fn text(&self, ui: &mut Ui, text: &str) {
      ui.label(
         RichText::new(text)
            .size(self.theme.typography.normal)
            .color(self.theme.colors.text),
      );
   }

   fn muted(&self, ui: &mut Ui, text: &str) {
      ui.label(
         RichText::new(text)
            .size(self.theme.typography.small)
            .color(self.theme.colors.text_muted),
      );
   }
}

impl eframe::App for FrameApp {
   /// Nothing may be painted behind the frame's rounded corners.
   fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
      [0.0, 0.0, 0.0, 0.0]
   }

   fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
      window_frame(ui, "egui-elements · custom window frame", |ui| {
         ui.spacing_mut().item_spacing = vec2(self.theme.spacing.md, self.theme.spacing.md);

         self.text(
            ui,
            "This window has no OS decorations. The title bar, the three controls and the",
         );
         self.text(
            ui,
            "eight resize grips are painted by window_frame, and every colour is a Theme",
         );
         self.text(
            ui,
            "slot — switch the palette and the chrome follows.",
         );
         self.muted(
            ui,
            "Drag the title bar to move the window, double-click it to maximize, and drag",
         );
         self.muted(ui, "an edge or a corner to resize.");

         ui.horizontal(|ui| {
            self.text(ui, "Theme");
            if let Some(new_theme) = utils::theme_switcher(&self.theme, ui) {
               self.theme = new_theme;
            }
            self.theme.install(ui.ctx());
         });

         if ui.add(Button::new("Open a modal")).clicked() {
            self.modal_open = true;
         }

         // `Modal::show` borrows the flag, so the footer reports through a local.
         let mut close_modal = false;
         let mut open = self.modal_open;
         Modal::new("window_frame_modal", &mut open)
            // Without a width a shrink-wrapping modal measures its body at width 0 and
            // ends up one word wide.
            .max_width(440.0)
            .heading("The window controls still work")
            .subtitle("Minimize, maximize and close stay clickable while this is open.")
            .footer(|ui| {
               if ui.add(Button::new("Got it")).clicked() {
                  close_modal = true;
               }
            })
            .show(ui.ctx(), |ui| {
               self.text(
                  ui,
                  "A modal owns egui's input layer, so every widget below it stops \
                   receiving clicks.",
               );
               self.text(
                  ui,
                  "The window controls are drawn above that layer instead of beside \
                   it — everything else stays behind.",
               );
            });
         self.modal_open = open && !close_modal;
      });
   }
}
