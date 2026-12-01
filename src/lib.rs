//! Widgets, themes, and optional components for [egui](https://github.com/emilk/egui).
//!
//! This crate is **not** a drop-in replacement for stock egui widgets. It
//! ships a themed widget set, a palette of built-in looks, a live theme
//! editor, and a few higher-level components (credentials form, QR image,
//! Linux/Windows QR scanner).
//!
//! # Quick start
//!
//! ```no_run
//! use egui::{Context, Ui};
//! use egui_elements::{Theme, ThemeKind};
//! use egui_elements::Button;
//!
//! fn ui(ctx: &Context, ui: &mut Ui) {
//!     let mut theme = Theme::new(ThemeKind::TokyoNight);
//!     theme.install(ctx);
//!
//!     if ui.add(Button::new("Save")).clicked() {
//!         // …
//!     }
//! }
//! ```
//!
//! Custom widgets pick up [`visuals`] from the installed
//! [`Theme`]. You can still override a single widget
//! with `.visuals(...)`.
//!
//! # Modules
//!
//! - [`theme`] / [`themes`] — palettes, [`ThemeKind`], install
//! - [`widgets`] — [`Button`] (with
//!   [`HoldSettings`] for configurable hold-to-confirm
//!   fills and completion bursts), [`Label`]
//!   (including [`Label::sections`](crate::widgets::Label::sections) for mixed styles),
//!   [`Checkbox`], [`Radio`], [`Slider`], [`ComboBox`], [`Row`], [`Menu`] / [`MenuItem`], [`Chip`],
//!   [`Divider`],
//!   [`Modal`], [`Toast`] / [`Toasts`], [`Indicator`], [`FpsMeter`], [`AvatarGroup`],
//!   [`SecureTextEdit`], [`MultiLabel`], the loaders ([`Spinner`],
//!   [`Ripple`], [`Orb`]), [`Window`]
//! - [`particles`] — [`Snow`],
//!   [`Light`] and
//!   [`Lightning`] with themed
//!   [`SnowSettings`] /
//!   [`LightSettings`] /
//!   [`LightningSettings`] windows
//! - [`components`] — feature-gated composites (`secure-types`, `qr-image`, `qr-scanner`)
//! - [`editor`] — live [`ThemeEditor`](crate::editor::ThemeEditor)
//! - [`layout`] — the axis solver behind the flex containers
//!   ([`Axis`](crate::layout::Axis), [`Justify`](crate::layout::Justify),
//!   [`CrossAlign`](crate::layout::CrossAlign))
//! - [`motion`] — eased value animation ([`Motion`], [`Easing`],
//!   [`animate`]) and interpolation ([`Lerp`])
//! - [`utils`] — [`theme_switcher`](crate::utils::theme_switcher), [`mix`],
//!   [`contrast_ratio`], HSLA helpers
//! - [`visuals`] — per-widget chrome (`ButtonVisuals`, `TextEditVisuals`, …)
//! - [`window_frame`](crate::window_frame::window_frame) — a custom OS window frame (title bar,
//!   controls, resize grips) painted from the installed theme
//! - [`gradient`] — [`Fill`] (a solid colour or a [`Gradient`]) and the two-stop mesh it paints
//!
//! # Features
//!
//! | Feature | What it enables |
//! |---------|-----------------|
//! | `serde` | `Serialize` / `Deserialize` on theme types; `egui/serde` |
//! | `lucide` | [`egui-lucide`](https://docs.rs/egui-lucide) SVG icons. Also enabled by `secure-types` and `qr-scanner`. |
//! | `secure-types` | [`SecureString`](https://docs.rs/secure-types) buffers, credentials form, virtual keyboard |
//! | `qr-image` | Encode a string as a QR [`Image`](egui::Image) |
//! | `qr-scanner` | Linux/Windows screen-capture QR scanner (`xcap` + `rqrr-zeroize`) |
//! | `elegance` | Push the current palette into [`egui-elegance`](https://docs.rs/egui-elegance) |
//! | `full` | All of the above |
//!
//! Run the showcase with:
//!
//! ```text
//! cargo run --example demo --features full
//! ```
//!
//! See the crate README for system packages required by `qr-scanner`.
//!
//! [`Button`], [`Label`], [`ComboBox`], [`Frame`], [`Window`], [`Spinner`] and [`Checkbox`] shadow
//! [`egui::Button`], [`egui::Label`], [`egui::ComboBox`], [`egui::Frame`], [`egui::Window`],
//! [`egui::Spinner`] and [`egui::Checkbox`]. Import this crate's widgets after `use egui::*`, or alias
//! one of them. [`Frame`] is the *interactive* frame; a static `egui::Frame` is what
//! [`Theme::surface_frame`] returns and what `Panel` / `CentralPanel` / `Window` / popup builders
//! take. [`Frame::from_egui`] and [`Frame::to_egui`] (or `From`) convert between them; hover / click
//! state and a gradient do not cross into `egui::Frame`.

mod glow;

pub mod announce;
pub mod components;
pub mod editor;
pub mod gradient;
pub mod layout;
pub mod motion;
pub mod particles;
pub mod theme;
pub mod themes;
pub mod utils;
pub mod visuals;
pub mod widgets;
pub mod window_frame;

pub use announce::Announcer;
pub use gradient::{Fill, Gradient, GradientDir};
pub use layout::{Column, Flex, Item, Table, TableScroll};
pub use motion::{
   Collapse, Easing, Fade, FadeMode, InteractT, Lerp, Motion, animate, animate_from, animate_with,
};
pub use particles::{
   Light, LightMotion, LightSettings, Lightning, LightningSettings, ParticleLayer, Snow,
   SnowSettings,
};
pub use theme::{
   ColorRole, ColorSlot, DerivedColor, Elevation, Surface, SurfaceState, Theme, ThemeKind,
   ThemeVariant,
};
pub use utils::{CONTRAST_AA_TEXT, CONTRAST_AA_UI, contrast_ratio, mix};
pub use widgets::{
   Avatar, AvatarGroup, AvatarVisuals, Badge, BadgeAnchor, BadgeBounce, BadgeBounceTrigger,
   BadgeCorner, BadgePulse, Button, Checkbox, CheckboxShadow, CheckboxVisuals, Chip, ChipRole,
   ComboBox, Divider, FpsMeter, FpsStats, Frame, FrameAccessibility, HoldBurst, HoldSettings,
   Indicator, IndicatorState, IntoModalId, Label, Menu, MenuItem, MenuSection, Modal, MultiLabel,
   Orb, Popover, PopoverSide, Radio, Ripple, Row, Slider, SliderVisuals, Spinner, SpinnerShadow,
   Spread, SubMenuItem, Switch, Tabs, TabsStyle, TabsVisuals, TextEdit, TextEditOutput, Toast,
   Toasts, ToggleShadow, ToggleVisuals, Window,
};
pub use window_frame::{WindowFrame, WindowFrameStyle, window_frame};

#[cfg(feature = "secure-types")]
pub use widgets::{SecureSpeech, SecureTextEdit};

#[cfg(any(feature = "secure-types", feature = "lucide"))]
pub use egui_lucide;

#[cfg(all(
   feature = "qr-scanner",
   any(target_os = "linux", target_os = "windows")
))]
pub use components::QRScanner;

#[cfg(feature = "secure-types")]
pub use components::{
   AnnouncedField, Announcement, CredentialsForm, InputField, SecureInputField, VirtualKeyboard,
};

#[cfg(feature = "qr-image")]
pub use components::QrImage;
