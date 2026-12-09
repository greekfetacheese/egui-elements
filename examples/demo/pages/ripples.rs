//! Ripples page for the unified demo (ported from `examples/ripples.rs`).
//! Sidebar → Ripples. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Ripple proof: the size ladder, the live knobs and the flat-colour override on a
//! filled surface.
//!

use eframe::egui::*;
use egui_elements::widgets::{Frame as Card, Ripple};
use egui_elements::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct RipplesPage {
   pub(crate) theme: Theme,
   size: f32,
   period: f32,
   delay: f32,
}

impl RipplesPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         size: 104.0,
         period: 1.5,
         delay: 0.1,
      }
   }

   /// The knob-driven loader: the theme ramp, in the size the sliders ask for.
   fn rippling(&self) -> Ripple {
      Ripple::new().size(self.size).period(self.period).delay(self.delay)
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
      ui.add(Slider::new(&mut self.size, 32.0..=200.0).text("size"));
      ui.add(Slider::new(&mut self.period, 0.4..=4.0).text("period"));
      ui.add(Slider::new(&mut self.delay, 0.0..=0.5).text("cell delay"));
   }
}

impl RipplesPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical()
         .id_salt("ripples_scroll")
         .auto_shrink([false, false])
         .show(ui, |ui| {
            let space = self.theme.spacing;

            let _bg = self.theme.colors.bg;

            ui.spacing_mut().item_spacing.y = space.md;

            self.section(ui, "Sizes");
            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.lg;
               for size in [32.0, 52.0, 80.0, 120.0] {
                  ui.add(Ripple::new().size(size));
               }
            });

            ui.add_space(space.sm);
            self.section(ui, "Knobs");
            self.knobs(ui);

            ui.add_space(space.sm);
            ui.horizontal(|ui| {
               ui.spacing_mut().item_spacing.x = space.lg;

               // The knob size is capped so the row still fits the panel.
               let knob = self.size.min(160.0);
               let (rect, _) = ui.allocate_exact_size(vec2(knob, knob), Sense::hover());
               self.rippling().size(knob).paint_at(ui, rect);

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
                           // one flat colour, so the loader reads on a saturated fill
                           let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                           Ripple::new().size(28.0).color(ink).paint_at(ui, rect);
                           ui.label(
                              RichText::new("Saving").size(self.theme.typography.normal).color(ink),
                           );
                        },
                     );
                  });

               // No delay: all nine cells light together, a single square pulse.
               let (rect, _) = ui.allocate_exact_size(vec2(160.0, 160.0), Sense::hover());
               Ripple::new().size(120.0).delay(0.0).color(self.theme.colors.info).paint_at(
                  ui,
                  Rect::from_center_size(rect.center(), vec2(120.0, 120.0)),
               );
            });
         });
   }
}
