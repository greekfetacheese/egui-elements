//! Orb page for the unified demo (ported from `examples/orb.rs`).
//! Sidebar → Orb. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Orb proof: the size ladder, the staggered label and the colour override on a
//! filled surface.
//!

use eframe::egui::*;
use egui_elements::widgets::{Frame as Card, Orb};
use egui_elements::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct OrbPage {
   pub(crate) theme: Theme,
   size: f32,
   period: f32,
   letter_delay: f32,
   text: String,
}

impl OrbPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         size: 180.0,
         period: 2.0,
         letter_delay: 0.1,
         text: "Generating".to_owned(),
      }
   }

   /// The knob-driven orb: the theme accent, in the size the sliders ask for.
   fn orbed(&self) -> Orb {
      Orb::new().size(self.size).period(self.period).letter_delay(self.letter_delay)
   }

   fn section(&self, ui: &mut Ui, title: &str) {
      ui.label(
         RichText::new(title)
            .size(self.theme.typography.large)
            .color(self.theme.colors.text),
      );
   }

   fn knobs(&mut self, ui: &mut Ui) {
      ui.spacing_mut().slider_width = 260.0;
      ui.add(Slider::new(&mut self.size, 32.0..=220.0).text("size"));
      ui.add(Slider::new(&mut self.period, 0.4..=4.0).text("period"));
      ui.add(Slider::new(&mut self.letter_delay, 0.0..=0.5).text("letter delay"));
      ui.text_edit_singleline(&mut self.text);
   }
}

impl OrbPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical()
         .id_salt("orb_scroll")
         .auto_shrink([false, false])
         .show(ui, |ui| {
            let space = self.theme.spacing;

            let _bg = self.theme.colors.bg;

            ui.spacing_mut().item_spacing.y = space.md;

            self.section(ui, "Sizes");
            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.lg;
               for size in [40.0, 64.0, 96.0, 140.0] {
                  ui.add(Orb::new().size(size));
               }
            });

            ui.add_space(space.sm);
            self.section(ui, "Knobs");
            self.knobs(ui);

            ui.add_space(space.sm);
            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.lg;

               ui.add(self.orbed().text(self.text.clone()));

               let accent = self.theme.colors.accent;
               let ink = self.theme.colors.ink_on(accent);
               Card::new()
                  .fill(accent)
                  .corner_radius(CornerRadius::same(12))
                  .inner_margin(Margin::same(24))
                  .show(ui, |ui| {
                     ui.allocate_ui_with_layout(
                        vec2(150.0, 40.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                           ui.spacing_mut().item_spacing.x = space.sm;
                           // a neutral ball, so the orb reads on a saturated fill
                           ui.add(Orb::new().size(28.0).color(ink));
                           ui.label(
                              RichText::new("Saving").size(self.theme.typography.normal).color(ink),
                           );
                        },
                     );
                  });

               // No label and no size: the ball alone, at the default square.
               ui.add(Orb::new());
            });
         });
   }
}
