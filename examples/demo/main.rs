//! Showcase for `egui-elements`: every widget, effect, engine and product
//! proof in one navigable binary.
//!
//! The header (theme switcher, theme editor, window/modal openers, FPS meter)
//! is the original demo's; the left sidebar selects a page. Each page lives
//! in `pages::` and owns its state; this shell syncs the active theme into
//! the visible page every frame.
//!
//! Run with: `cargo run --example demo --features full`

mod pages;

use std::time::Instant;

use eframe::egui::*;
use egui_elements::editor::ThemeEditor;
use egui_elements::theme::{Theme, ThemeKind};
use egui_elements::utils;
use egui_elements::widgets::{Button, FpsMeter, Toasts};

use pages::{
   AvatarPage, BadgePage, CheckboxPage, ComboBoxPage, EmailPage, FPSmeterPage, GradientPage,
   HoldtoconfirmPage, IndicatorPage, LabelsectionsPage, LayoutPage, LightglowPage, LightningPage,
   MenuPage, MotionPage, OrbPage, OverviewPage, ParticlessnowPage, PopoverPage, PortfoliotablePage,
   RadioPage, RipplesPage, RowPage, SecurecredentialsPage, SliderPage, SpinnerPage, SwitchPage,
   TabsPage, TelegramPage, TexteditsPage, ToastPage,
};

/// Pages in sidebar order, grouped for the nav column.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
   Overview,
   Avatar,
   Badge,
   Checkbox,
   ComboBox,
   FPSMeter,
   Indicator,
   LabelSections,
   Menu,
   Popover,
   Radio,
   Row,
   Slider,
   Spinner,
   Switch,
   Tabs,
   TextEdits,
   Toast,
   Gradient,
   Layout,
   Motion,
   PortfolioTable,
   HoldToConfirm,
   Light,
   Lightning,
   Orb,
   Particles,
   Ripples,
   SecureCredentials,
   Email,
   Telegram,
}

const NAV_GROUPS: &[(&str, &[Page])] = &[
   ("Showcase", &[Page::Overview]),
   (
      "Widgets",
      &[
         Page::Avatar,
         Page::Badge,
         Page::Checkbox,
         Page::ComboBox,
         Page::FPSMeter,
         Page::Indicator,
         Page::LabelSections,
         Page::Menu,
         Page::Popover,
         Page::Radio,
         Page::Row,
         Page::Slider,
         Page::Spinner,
         Page::Switch,
         Page::Tabs,
         Page::TextEdits,
         Page::Toast,
      ],
   ),
   (
      "Foundations",
      &[
         Page::Gradient,
         Page::Layout,
         Page::Motion,
         Page::PortfolioTable,
      ],
   ),
   (
      "Effects",
      &[
         Page::HoldToConfirm,
         Page::Light,
         Page::Lightning,
         Page::Orb,
         Page::Particles,
         Page::Ripples,
      ],
   ),
   ("Components", &[Page::SecureCredentials]),
   ("Applications", &[Page::Email, Page::Telegram]),
];

impl Page {
   fn title(self) -> &'static str {
      match self {
         Page::Overview => "Overview",
         Page::Avatar => "Avatar",
         Page::Badge => "Badge",
         Page::Checkbox => "Checkbox",
         Page::ComboBox => "ComboBox",
         Page::FPSMeter => "FPS meter",
         Page::Indicator => "Indicator",
         Page::LabelSections => "Label sections",
         Page::Menu => "Menu",
         Page::Popover => "Popover",
         Page::Radio => "Radio",
         Page::Row => "Row",
         Page::Slider => "Slider",
         Page::Spinner => "Spinner",
         Page::Switch => "Switch",
         Page::Tabs => "Tabs",
         Page::TextEdits => "Text edits",
         Page::Toast => "Toast",
         Page::Gradient => "Gradient",
         Page::Layout => "Layout",
         Page::Motion => "Motion",
         Page::PortfolioTable => "Portfolio table",
         Page::HoldToConfirm => "Hold to confirm",
         Page::Light => "Light glow",
         Page::Lightning => "Lightning",
         Page::Orb => "Orb",
         Page::Particles => "Particles (snow)",
         Page::Ripples => "Ripples",
         Page::SecureCredentials => "Secure credentials",
         Page::Email => "Email",
         Page::Telegram => "Telegram",
      }
   }
}

fn main() -> eframe::Result {
   let options = eframe::NativeOptions {
      viewport: ViewportBuilder::default()
         .with_title("egui-elements demo")
         .with_inner_size([1320.0, 860.0])
         .with_resizable(true)
         // The Linux QR scanner is a fullscreen transparent overlay that shows the
         // desktop through itself. eframe's glow backend builds one GL config for
         // the whole process from this flag, so without it the overlay is an opaque
         // 24-bit window and the scanner only ever sees itself. Panels paint every
         // pixel, so an ARGB root window looks unchanged.
         .with_transparent(true),
      ..Default::default()
   };

   eframe::run_native(
      "egui-elements demo",
      options,
      Box::new(|cc| {
         egui_extras::install_image_loaders(&cc.egui_ctx);
         Ok(Box::new(DemoApp::new(cc)))
      }),
   )
}

struct DemoApp {
   theme: Theme,
   editor: ThemeEditor,
   page: Page,
   fps: FpsMeter,
   overview: OverviewPage,
   avatar: AvatarPage,
   badge: BadgePage,
   checkbox: CheckboxPage,
   combo_box: ComboBoxPage,
   fps_meter: FPSmeterPage,
   indicator: IndicatorPage,
   label_sections: LabelsectionsPage,
   menu: MenuPage,
   popover: PopoverPage,
   radio: RadioPage,
   row: RowPage,
   slider: SliderPage,
   spinner: SpinnerPage,
   switch_: SwitchPage,
   tabs: TabsPage,
   text_edits: TexteditsPage,
   toast: ToastPage,
   gradient: GradientPage,
   layout: LayoutPage,
   motion: MotionPage,
   portfolio_table: PortfoliotablePage,
   hold_to_confirm: HoldtoconfirmPage,
   light: LightglowPage,
   lightning: LightningPage,
   orb: OrbPage,
   particles: ParticlessnowPage,
   ripples: RipplesPage,
   secure_credentials: SecurecredentialsPage,
   email: EmailPage,
   telegram: TelegramPage,
}

impl DemoApp {
   fn new(cc: &eframe::CreationContext<'_>) -> Self {
      let mut theme = Theme::new(ThemeKind::TokyoNight);
      theme.install(&cc.egui_ctx);

      let mut editor = ThemeEditor::new();
      editor.set_io(
         |theme| {
            let Some(path) = rfd::FileDialog::new()
               .add_filter("egui-elements theme", &["json"])
               .set_file_name(format!(
                  "{}.json",
                  theme.kind.to_str().replace(' ', "-").to_lowercase()
               ))
               .save_file()
            else {
               return Ok(None);
            };

            let json = serde_json::to_string_pretty(theme).map_err(|error| error.to_string())?;
            std::fs::write(&path, json).map_err(|error| error.to_string())?;

            Ok(Some(format!("Saved {}", path.display())))
         },
         || {
            let Some(path) =
               rfd::FileDialog::new().add_filter("egui-elements theme", &["json"]).pick_file()
            else {
               return Ok(None);
            };

            let json = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
            let theme: Theme = serde_json::from_str(&json).map_err(|error| error.to_string())?;

            Ok(Some(theme))
         },
      );

      Self {
         theme,
         editor,
         page: Page::Overview,
         fps: FpsMeter::new().open(false),
         overview: OverviewPage::new(),
         avatar: AvatarPage::new(&cc.egui_ctx),
         badge: BadgePage::new(),
         checkbox: CheckboxPage::new(),
         combo_box: ComboBoxPage::new(),
         fps_meter: FPSmeterPage::new(),
         indicator: IndicatorPage::new(),
         label_sections: LabelsectionsPage::new(),
         menu: MenuPage::new(),
         popover: PopoverPage::new(),
         radio: RadioPage::new(),
         row: RowPage::new(),
         slider: SliderPage::new(),
         spinner: SpinnerPage::new(),
         switch_: SwitchPage::new(),
         tabs: TabsPage::new(),
         text_edits: TexteditsPage::new(),
         toast: ToastPage::new(),
         gradient: GradientPage::new(),
         layout: LayoutPage::new(),
         motion: MotionPage::new(),
         portfolio_table: PortfoliotablePage::new(),
         hold_to_confirm: HoldtoconfirmPage::new(),
         light: LightglowPage::new(),
         lightning: LightningPage::new(),
         orb: OrbPage::new(),
         particles: ParticlessnowPage::new(),
         ripples: RipplesPage::new(),
         secure_credentials: SecurecredentialsPage::new(),
         email: EmailPage::new(),
         telegram: TelegramPage::new(),
      }
   }

   /// The header from the original demo, unchanged: brand and subtitle on the
   /// left, FPS and editor toggles, window/modal openers and the theme
   /// switcher on the right. The openers jump to the Overview page, which
   /// owns the window and modal overlays.
   fn header(&mut self, ui: &mut Ui) {
      ui.horizontal(|ui| {
         ui.spacing_mut().button_padding = self.theme.button_padding;

         ui.label(
            RichText::new("egui-elements")
               .size(self.theme.typography.very_large)
               .color(self.theme.colors.accent)
               .strong(),
         );
         ui.add_space(10.0);
         ui.label(
            RichText::new("Theme palette & widget showcase")
               .size(self.theme.typography.small)
               .color(self.theme.colors.text_muted),
         );

         ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let fps_open = self.fps.is_open();
            let fps_text = if fps_open { "Hide FPS" } else { "Show FPS" };
            if ui.add(Button::new(fps_text).min_size(vec2(96.0, 28.0))).clicked() {
               self.fps.set_open(!fps_open);
            }

            ui.add_space(8.0);

            let editor_text = if self.editor.open {
               "Close Editor"
            } else {
               "Theme Editor"
            };
            let editor_btn = Button::new(editor_text).min_size(vec2(120.0, 28.0));
            if ui.add(editor_btn).clicked() {
               self.editor.open = !self.editor.open;
            }

            ui.add_space(8.0);

            let window_btn = Button::new("Open Window").min_size(vec2(120.0, 28.0));
            if ui.add(window_btn).clicked() {
               self.page = Page::Overview;
               self.overview.window_open = true;
            }

            ui.add_space(8.0);

            let modal_btn = Button::new("Open Modal").min_size(vec2(120.0, 28.0));
            if ui.add(modal_btn).clicked() {
               self.page = Page::Overview;
               self.overview.modal_open = true;
            }

            ui.add_space(12.0);

            if let Some(new_theme) = utils::theme_switcher(&self.theme, ui) {
               self.theme = new_theme;
            }
         });
      });
   }

   /// Left scrollable navigation: one selectable row per page, grouped like a
   /// documentation site's sidebar.
   fn nav(&mut self, ui: &mut Ui) {
      ui.label(
         RichText::new("Showcase")
            .size(self.theme.typography.large)
            .color(self.theme.colors.text)
            .strong(),
      );
      ui.add_space(10.0);

      ScrollArea::vertical()
         .id_salt("demo_nav_scroll")
         .auto_shrink([false, false])
         .show(ui, |ui| {
            for (group, pages) in NAV_GROUPS {
               ui.label(
                  RichText::new(*group)
                     .size(self.theme.typography.small)
                     .color(self.theme.colors.text_muted)
                     .strong(),
               );
               ui.add_space(4.0);

               for page in *pages {
                  if ui.selectable_label(self.page == *page, page.title()).clicked() {
                     self.page = *page;
                  }
               }

               ui.add_space(14.0);
            }
         });
   }

   /// Clone the shell theme into the active page. `Theme` is `Clone` but not
   /// `PartialEq`, and one clone per frame into one page is the whole sync.
   fn sync_theme(&mut self) {
      match self.page {
         Page::Overview => self.overview.theme = self.theme.clone(),
         Page::Avatar => self.avatar.theme = self.theme.clone(),
         Page::Badge => self.badge.theme = self.theme.clone(),
         Page::Checkbox => self.checkbox.theme = self.theme.clone(),
         Page::ComboBox => self.combo_box.theme = self.theme.clone(),
         Page::FPSMeter => self.fps_meter.theme = self.theme.clone(),
         Page::Indicator => self.indicator.theme = self.theme.clone(),
         Page::LabelSections => self.label_sections.theme = self.theme.clone(),
         Page::Menu => self.menu.theme = self.theme.clone(),
         Page::Popover => self.popover.theme = self.theme.clone(),
         Page::Radio => self.radio.theme = self.theme.clone(),
         Page::Row => self.row.theme = self.theme.clone(),
         Page::Slider => self.slider.theme = self.theme.clone(),
         Page::Spinner => self.spinner.theme = self.theme.clone(),
         Page::Switch => self.switch_.theme = self.theme.clone(),
         Page::Tabs => self.tabs.theme = self.theme.clone(),
         Page::TextEdits => self.text_edits.theme = self.theme.clone(),
         Page::Toast => self.toast.theme = self.theme.clone(),
         Page::Gradient => self.gradient.theme = self.theme.clone(),
         Page::Layout => self.layout.theme = self.theme.clone(),
         Page::Motion => self.motion.theme = self.theme.clone(),
         Page::PortfolioTable => self.portfolio_table.theme = self.theme.clone(),
         Page::HoldToConfirm => self.hold_to_confirm.theme = self.theme.clone(),
         Page::Light => self.light.theme = self.theme.clone(),
         Page::Lightning => self.lightning.theme = self.theme.clone(),
         Page::Orb => self.orb.theme = self.theme.clone(),
         Page::Particles => self.particles.theme = self.theme.clone(),
         Page::Ripples => self.ripples.theme = self.theme.clone(),
         Page::SecureCredentials => self.secure_credentials.theme = self.theme.clone(),
         Page::Email => self.email.theme = self.theme.clone(),
         Page::Telegram => self.telegram.theme = self.theme.clone(),
      }
   }

   fn dispatch(&mut self, ui: &mut Ui) {
      match self.page {
         Page::Overview => self.overview.show(ui),
         Page::Avatar => self.avatar.show(ui),
         Page::Badge => self.badge.show(ui),
         Page::Checkbox => self.checkbox.show(ui),
         Page::ComboBox => self.combo_box.show(ui),
         Page::FPSMeter => self.fps_meter.show(ui),
         Page::Indicator => self.indicator.show(ui),
         Page::LabelSections => self.label_sections.show(ui),
         Page::Menu => self.menu.show(ui),
         Page::Popover => self.popover.show(ui),
         Page::Radio => self.radio.show(ui),
         Page::Row => self.row.show(ui),
         Page::Slider => self.slider.show(ui),
         Page::Spinner => self.spinner.show(ui),
         Page::Switch => self.switch_.show(ui),
         Page::Tabs => self.tabs.show(ui),
         Page::TextEdits => self.text_edits.show(ui),
         Page::Toast => self.toast.show(ui),
         Page::Gradient => self.gradient.show(ui),
         Page::Layout => self.layout.show(ui),
         Page::Motion => self.motion.show(ui),
         Page::PortfolioTable => self.portfolio_table.show(ui),
         Page::HoldToConfirm => self.hold_to_confirm.show(ui),
         Page::Light => self.light.show(ui),
         Page::Lightning => self.lightning.show(ui),
         Page::Orb => self.orb.show(ui),
         Page::Particles => self.particles.show(ui),
         Page::Ripples => self.ripples.show(ui),
         Page::SecureCredentials => self.secure_credentials.show(ui),
         Page::Email => self.email.show(ui),
         Page::Telegram => self.telegram.show(ui),
      }
   }
}

impl eframe::App for DemoApp {
   /// eframe clears every viewport with a 71 %-alpha dark grey by default, and
   /// the Linux QR overlay is part of the screenshot: that film is baked into
   /// what the scanner decodes. The panels paint their own opaque background, so
   /// a transparent clear only reaches the overlay.
   fn clear_color(&self, _visuals: &Visuals) -> [f32; 4] {
      [0.0, 0.0, 0.0, 0.0]
   }

   fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
      let start = Instant::now();

      Panel::top("header")
         .frame(
            Frame::new()
               .fill(self.theme.colors.bg)
               .inner_margin(Margin::symmetric(16, 12))
               .stroke(Stroke::new(1.0, self.theme.colors.border)),
         )
         .show(ui, |ui| self.header(ui));

      if let Some(new_theme) = self.editor.show(&mut self.theme, ui) {
         self.theme = new_theme;
      }

      self.theme.install(ui.ctx());
      self.sync_theme();

      Panel::left("demo_nav")
         .resizable(true)
         .default_size(224.0)
         .frame(
            Frame::new()
               .fill(self.theme.colors.widget_bg)
               .inner_margin(Margin::same(12))
               .stroke(Stroke::new(1.0, self.theme.colors.border)),
         )
         .show(ui, |ui| self.nav(ui));

      if self.page == Page::Email {
         // The email page is a product shell of its own panels; showing it on
         // the root Ui lets its panels nest to the right of the nav sidebar.
         self.email.show(ui);
      } else {
         let bg = self.theme.colors.bg;
         CentralPanel::default()
            .frame(Frame::new().fill(bg).inner_margin(Margin::same(10)))
            .show(ui, |ui| {
               ui.spacing_mut().button_padding = self.theme.button_padding;
               self.dispatch(ui);
            });
      }

      // The meter measures this demo's own frame: tick once with the host
      // clock, then paint the floating window (a no-op while it is closed).
      self.fps.frame(start.elapsed());
      if self.fps.show_window(ui.ctx()).is_some() {
         // The meter never schedules frames; keep the demo live while its
         // window is open.
         ui.ctx().request_repaint();
      }

      // The toast stack is an overlay (Order::Tooltip): render it after every panel
      // so it floats above them, whichever surface fired it.
      Toasts::new().render(ui.ctx());
   }
}
