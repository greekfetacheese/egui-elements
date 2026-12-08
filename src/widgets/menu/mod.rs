//! Action menus — a popup list of items attached to a trigger [`Response`].
//!
//! [`Menu`] opens a popup below a trigger widget when the trigger is clicked.
//! [`MenuItem`] is the styled leaf inside the popup: label on the left, optional
//! keyboard-shortcut hint on the right, optional `danger` tint for destructive
//! actions. [`MenuSection`] labels a group of rows, and [`SubMenuItem`] opens a
//! flyout child menu. Separators between groups use the stock `ui.separator()`.
//!
//! ```no_run
//! # use egui::Ui;
//! # use egui_elements::widgets::{Button, Menu, MenuItem};
//! # fn menus(ui: &mut Ui) {
//! let trigger = ui.add(Button::new("⋯").small());
//! Menu::new("row_actions").show_below(&trigger, |ui| {
//!    if ui.add(MenuItem::new("Edit").shortcut("⌘ E")).clicked() {
//!       // …
//!    }
//!    ui.separator();
//!    if ui.add(MenuItem::new("Delete").danger()).clicked() { /* … */ }
//! });
//! # }
//! ```
//!
//! The popup is dismissed by clicking any item, clicking outside, or pressing
//! `Esc`. Keyboard navigation (arrows + Enter) is not implemented in this
//! version.
//!
//! Forked from [`egui-elegance`](https://github.com/matrix-research-inc/egui-elegance)
//! 0.18.1 `src/menu.rs` (MIT OR Apache-2.0, © Stephen Berry), adapted to this
//! crate's [`Theme`](crate::theme::Theme) slots and spacing tokens.

mod item;
mod menu;
mod section;
mod shared;
mod submenu;

pub use item::MenuItem;
pub use menu::Menu;
pub use section::MenuSection;
pub use submenu::SubMenuItem;
