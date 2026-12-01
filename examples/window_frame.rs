//! Custom window frame: the native OS chrome is off, and [`WindowFrame`] draws the title
//! bar, the three window controls and the eight resize grips from a [`WindowFrameStyle`].
//!
//! Switch the palette in the body: the card, the controls and the outline repaint with it, and
//! the title strip flips between the dark and the light native ramp. Open the modal: the window
//! controls stay clickable while the page behind them does not.
//!
//! The card floats on a transparent band, because epaint cannot paint a shadow outside the
//! window surface — that band is [`WindowFrameStyle::shadow_margin`].
//!
//! Run with: `cargo run --example window_frame`

use eframe::egui::*;
use egui_elements::utils;
use egui_elements::widgets::{Button, Modal};
use egui_elements::window_frame::{WindowFrame, WindowFrameStyle};
use egui_elements::{Theme, ThemeKind};

fn main() -> eframe::Result {
   let options = eframe::NativeOptions {
      viewport: ViewportBuilder::default()
         .with_title("egui-elements window_frame")
         // The window is the card plus the shadow band on every side.
         .with_inner_size([820.0, 540.0])
         .with_min_inner_size([520.0, 380.0])
         // Rounded corners and the shadow band both need a transparent surface, and dropping
         // the OS chrome is the whole point of the example.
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

      // A window opened from a terminal is routinely mapped unfocused, and egui-winit drops
      // `StartDrag` while the window is unfocused. The frame re-issues a drag once it has focus;
      // asking for the focus up front means the very first drag already works.
      cc.egui_ctx.send_viewport_cmd(ViewportCommand::Focus);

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
   /// Nothing may be painted behind the card's rounded corners or in its shadow band.
   fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
      [0.0, 0.0, 0.0, 0.0]
   }

   fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
      // `native` keeps the two fixed title ramps and a soft shadow; everything else is the
      // installed palette, so the theme switcher below still repaints the card.
      let style = WindowFrameStyle::native(&self.theme);

      WindowFrame::new("egui-elements · custom window frame")
         .style(style)
         .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(self.theme.spacing.md, self.theme.spacing.md);

            self.text(
               ui,
               "This window has no OS decorations. The title strip, the three controls and the",
            );
            self.text(
               ui,
               "eight resize grips are painted by WindowFrame from a WindowFrameStyle, so the",
            );
            self.text(
               ui,
               "chrome is a struct of colours and metrics rather than a set of constants.",
            );
            self.muted(
               ui,
               "The strip is a fixed ramp — dark palettes take the dark one, light ones the light",
            );
            self.muted(
               ui,
               "— while the card, the outline and the controls still follow the palette.",
            );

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
