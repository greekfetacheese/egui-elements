//! Row page for the unified demo (ported from `examples/row.rs`).
//! Sidebar → Row. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! Row proof: navigation rows, a subtitle row, selection, and trailing controls.
//!

use eframe::egui::*;
use egui_elements::egui_lucide::Lucide;
use egui_elements::widgets::{Checkbox, Frame as Card, Label, Row, Switch};
use egui_elements::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct RowPage {
   pub(crate) theme: Theme,
   page: usize,
   notifications: bool,
   sounds: bool,
   last: &'static str,
}

impl RowPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         page: 0,
         notifications: true,
         sounds: false,
         last: "none",
      }
   }

   fn rows(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;
      let colors = self.theme.colors;
      let size = self.theme.typography.normal;
      let heading = self.theme.typography.large;

      ui.label(RichText::new("Rows").size(heading).color(colors.text).strong());
      ui.label(
         RichText::new(
            "Icon + title (+ subtitle) + optional trailing control, on the themed hover and selection plate.",
         )
         .size(size)
         .color(colors.text_muted),
      );

      ui.add_space(space.lg);

      Card::new()
         .fill(colors.widget_bg)
         .corner_radius(CornerRadius::same(12))
         .inner_margin(space.margin(space.md))
         .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;

            for (index, (icon, label)) in [
               (Lucide::Pencil, "Edit profile"),
               (Lucide::Bell, "Notifications"),
               (Lucide::ShieldCheck, "Privacy and security"),
            ]
            .into_iter()
            .enumerate()
            {
               let row = Row::new(
                  icon.image(),
                  RichText::new(label).size(size).color(colors.text),
               )
               .chevron(true)
               .selected(self.page == index)
               .id_salt(("nav", index));

               if ui.add(row).clicked() {
                  self.page = index;
                  self.last = label;
               }
            }

            ui.add_space(space.sm);

            ui.add(
               Row::new(
                  Lucide::MessageSquare.image(),
                  RichText::new("Sounds and popups").size(size).color(colors.text),
               )
               .subtitle(
                  RichText::new("Play a sound and show a banner for new messages")
                     .size(self.theme.typography.small)
                     .color(colors.text_muted),
               )
               .trailing(|ui| {
                  ui.add(Switch::without_text(&mut self.notifications));
               })
               .id_salt("sounds"),
            );

            ui.add(
               Row::new(
                  Lucide::Download.image(),
                  RichText::new("Download path").size(size).color(colors.text),
               )
               .trailing(|ui| {
                  ui.add(
                     Label::new(
                        RichText::new("Default folder")
                           .size(self.theme.typography.small)
                           .color(colors.accent),
                        None,
                     )
                     .interactive(false),
                  );
               })
               .id_salt("path"),
            );

            ui.add(
               Row::new(
                  Lucide::Images.image(),
                  RichText::new("Save to gallery").size(size).color(colors.text),
               )
               .trailing(|ui| {
                  ui.add(Checkbox::without_text(&mut self.sounds));
               })
               .id_salt("gallery"),
            );

            ui.add(
               Row::new(
                  Lucide::Trash.image(),
                  RichText::new("Clear cache").size(size).color(colors.error),
               )
               .chevron(true)
               .id_salt("clear"),
            );
         });

      ui.add_space(space.md);

      ui.label(
         RichText::new(format!(
            "Selected page: {} · notifications {} · last clicked: {}",
            self.page, self.notifications, self.last
         ))
         .size(self.theme.typography.small)
         .color(colors.text_muted),
      );
   }
}

impl RowPage {
   pub fn show(&mut self, ui: &mut Ui) {
      let _space = self.theme.spacing;

      let _colors = self.theme.colors;

      let _heading = self.theme.typography.large;

      ScrollArea::vertical().show(ui, |ui| self.rows(ui));
   }
}
