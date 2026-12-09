//! Label sections page for the unified demo (ported from `examples/label_sections.rs`).
//! Sidebar → Label sections. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Mixed-style wrapping labels (`Label::sections`).
//!
//! Drag the width slider to see a sentence wrap across bold/italic/underline

use eframe::egui::*;
use egui_elements::theme::{Theme, ThemeKind};
use egui_elements::widgets::{Label, Slider};

#[allow(dead_code)]
pub struct LabelsectionsPage {
   pub(crate) theme: Theme,
   column_width: f32,
}

impl LabelsectionsPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);
      Self {
         theme,
         column_width: 420.0,
      }
   }

   fn paragraph(ui: &mut Ui, size: f32, parts: impl IntoIterator<Item = RichText>) {
      ui.add(
         Label::sections(parts, None)
            .size(size)
            .wrap()
            .fill_width(true)
            .interactive(false),
      );
   }
}

impl LabelsectionsPage {
   pub fn show(&mut self, ui: &mut Ui) {
      ScrollArea::vertical()
         .id_salt("label_sections_scroll")
         .auto_shrink([false, false])
         .show(ui, |ui| {
            let space = self.theme.spacing;

            ui.spacing_mut().item_spacing.y = space.md;

            ui.label(
               RichText::new(
                  "One wrapping galley, several RichText spans. RichText::strong is a stronger color, not a bold font.",
               )
               .small()
               .weak(),
            );

            ui.add(Slider::new(&mut self.column_width, 160.0..=640.0).text("column width"));

            let size = self.theme.typography.large;
            ui.set_max_width(self.column_width);
            ui.vertical(|ui| {
               ui.set_width(self.column_width);
               ui.spacing_mut().item_spacing.y = space.md;

               Self::paragraph(
                  ui,
                  size,
                  [
                     "Zeus can download token icons from ".into(),
                     RichText::new("app.com").strong(),
                     " so unknown tokens show an image instead of a placeholder.".into(),
                  ],
               );
               Self::paragraph(
                  ui,
                  size,
                  [
                     "Zeus can also look up verified contract names on ".into(),
                     RichText::new("app.dev").strong(),
                     " when you sign a transaction or message.".into(),
                  ],
               );
               Self::paragraph(
                  ui,
                  size,
                  [
                     "Zeus can check ".into(),
                     RichText::new("GitHub").strong(),
                     " for a newer release on startup.".into(),
                  ],
               );
               Self::paragraph(
                  ui,
                  size,
                  [
                     "These are optional and just do http calls to third-party servers. No telemetry or data collection involved.".into(),
                  ],
               );
               Self::paragraph(ui, size, ["You can change this later in Settings/General.".into()]);

               ui.separator();

               Self::paragraph(
                  ui,
                  size,
                  [
                     "Also ".into(),
                     RichText::new("italics").italics(),
                     ", ".into(),
                     RichText::new("underline").underline(),
                     ", ".into(),
                     RichText::new("strikethrough").strikethrough(),
                     ", and ".into(),
                     RichText::new("code").code(),
                     " in the same wrapping sentence.".into(),
                  ],
               );
            });
         });
   }
}
