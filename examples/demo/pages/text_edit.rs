//! Text edits page for the unified demo (ported from `examples/text_edit.rs`).
//! Sidebar → Text edits. Controls that the standalone example exposed in its header
//! live on this page; the theme, editor and FPS meter come from the demo shell.
//! TextEdit proof: a search field, a composer and a character limit.
//!

use eframe::egui::*;
use egui_elements::widgets::{Frame as Card, SecureTextEdit as TextEdit};
use egui_elements::{Theme, ThemeKind};

#[allow(dead_code)]
pub struct TexteditsPage {
   pub(crate) theme: Theme,
   search: String,
   message: String,
   handle: String,
   sent: Option<String>,
}

impl TexteditsPage {
   pub fn new() -> Self {
      let theme = Theme::new(ThemeKind::TokyoNight);

      Self {
         theme,
         search: String::new(),
         message: String::new(),
         handle: String::new(),
         sent: None,
      }
   }

   fn card(&mut self, ui: &mut Ui) {
      let space = self.theme.spacing;
      let colors = self.theme.colors;
      let normal = self.theme.typography.normal;

      Card::new()
         .fill(colors.widget_bg)
         .corner_radius(CornerRadius::same(12))
         .inner_margin(space.margin(space.xl))
         .show(ui, |ui| {
            ui.label(RichText::new("Themed text edits").size(normal).color(colors.text).strong());
            ui.label(
               RichText::new("Same widget as the secure field, named for the common case.")
                  .size(normal)
                  .color(colors.text_muted),
            );
            ui.add_space(space.lg);

            ui.label(RichText::new("Search").size(normal).color(colors.text_muted));
            ui.add(
               TextEdit::singleline(&mut self.search)
                  .hint_text("Search chats")
                  .desired_width(320.0),
            );
            ui.add_space(space.lg);

            ui.label(
               RichText::new("Composer (3 rows, Ctrl+Enter sends)")
                  .size(normal)
                  .color(colors.text_muted),
            );
            let composer = ui.add(
               TextEdit::multiline(&mut self.message)
                  .hint_text("Message")
                  .desired_width(400.0)
                  .desired_rows(3)
                  .return_key(KeyboardShortcut::new(Modifiers::CTRL, Key::Enter)),
            );
            let submit = composer.has_focus()
               && ui.input(|input| input.modifiers.ctrl && input.key_pressed(Key::Enter));
            if submit {
               self.sent = Some(self.message.clone());
            }
            ui.add_space(space.lg);

            ui.label(RichText::new("Handle (16 characters)").size(normal).color(colors.text_muted));
            ui.add(
               TextEdit::singleline(&mut self.handle)
                  .hint_text("@handle")
                  .char_limit(16)
                  .desired_width(220.0),
            );
            ui.label(
               RichText::new(format!("{}/16", self.handle.chars().count()))
                  .size(normal)
                  .color(colors.text_muted),
            );

            if let Some(sent) = &self.sent {
               ui.add_space(space.md);
               ui.label(RichText::new(format!("Sent: {sent}")).size(normal).color(colors.success));
            }
         });
   }
}

impl TexteditsPage {
   pub fn show(&mut self, ui: &mut Ui) {
      let _space = self.theme.spacing;

      let _bg = self.theme.colors.bg;

      ScrollArea::vertical().show(ui, |ui| self.card(ui));
   }
}
