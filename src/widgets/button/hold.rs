//! [`HoldSettings`] — public knobs for [`Button`](crate::widgets::Button)'s hold action, plus a themed settings window.

use egui::{Color32, Context, Slider, Ui};

use super::{HOLD_GLOW_END, HOLD_GLOW_START};
use crate::particles::LightningSettings;
use crate::particles::shared::{begin_body, settings_window};

/// Softness that reproduces the shared glow fan exactly.
const DEFAULT_GLOW_SOFTNESS: f32 = 1.0;

/// Completion burst drawn when a hold-to-confirm button reaches 100 %.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoldBurst {
   /// No completion effect; a completed hold paints nothing extra.
   Off,
   /// An expanding radial glow at the button's centre, fading out.
   #[default]
   Glow,
   /// A lightning bolt and flash struck across the button.
   Lightning,
}

impl HoldBurst {
   /// Human-readable name, used by the settings window's kind selector.
   pub const fn to_str(self) -> &'static str {
      match self {
         Self::Off => "Off",
         Self::Glow => "Glow",
         Self::Lightning => "Lightning",
      }
   }
}

/// Knobs for a hold-to-confirm button: the hold duration, the progressive fill
/// and the completion burst.
///
/// [`Button::hold_settings`](crate::widgets::Button::hold_settings) replaces the
/// whole configuration at once; the per-field shortcuts
/// [`Button::hold`](crate::widgets::Button::hold),
/// [`Button::hold_fill`](crate::widgets::Button::hold_fill) and
/// [`Button::hold_burst`](crate::widgets::Button::hold_burst) compose field by
/// field instead.
///
/// The defaults reproduce the look of a button that configures nothing: a 1 s
/// hold, the theme's accent colour, and a 300 ms [`HoldBurst::Glow`] burst.
///
/// With the `serde` feature enabled the whole struct is serializable, so a host
/// can persist it as part of its own settings instead of copying each knob.
/// Deserialization ignores unknown fields (serde's default) and fills missing
/// ones from [`HoldSettings::default`], so a file written before a knob existed
/// still loads and that knob takes its default — which is what lets a host
/// persist this type across crate upgrades. [`Self::open`] is serialized like
/// every other field; a host that owns the settings window sets it to `false`
/// after loading.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoldSettings {
   /// Settings-window visibility. Default `false` (the example opens it).
   ///
   /// [`Button`](crate::widgets::Button) ignores this field; it exists so a host
   /// can keep one settings value for both the window and the buttons.
   pub open: bool,
   /// Hold duration in seconds; `0.0` or less means "not a hold button".
   ///
   /// Default `1.0`.
   pub seconds: f32,
   /// Sweep colour at the start of the hold, or `None` for the installed
   /// theme's [`colors.accent`](crate::theme::ThemeColors::accent).
   ///
   /// Default `None`.
   pub fill_from: Option<Color32>,
   /// Sweep colour at completion. When `Some`, the sweep shifts from
   /// [`Self::fill_from`] towards this colour as the hold fills; `None` keeps it
   /// solid.
   ///
   /// Default `None`.
   pub fill_to: Option<Color32>,
   /// Completion effect. Default [`HoldBurst::Glow`].
   pub burst: HoldBurst,
   /// Burst colour, or `None` for the resolved fill colour at completion.
   ///
   /// Default `None`.
   pub burst_color: Option<Color32>,
   /// Multiplier over the effect's own profile, in `0.0..=1.0`. `0.0` disables
   /// the burst entirely.
   ///
   /// Default `1.0`.
   pub burst_intensity: f32,
   /// Burst duration in milliseconds. Default `300.0`.
   pub burst_ms: f32,
   /// Number of bolts for a [`HoldBurst::Lightning`] burst; ignored by the other
   /// kinds.
   ///
   /// Default `1`.
   pub burst_bolts: usize,
   /// Branch recursion depth for a [`HoldBurst::Lightning`] burst (`0` draws the
   /// trunk only); ignored by the other kinds.
   ///
   /// Default `1`.
   pub burst_branch_depth: u32,
   /// Core stroke thickness of a [`HoldBurst::Lightning`] burst, in pixels;
   /// ignored by the other kinds.
   ///
   /// Default `2.0`, the [`LightningSettings::default`] value (see
   /// `DEFAULT_THICKNESS` in `particles/lightning/effect.rs`).
   pub burst_thickness: f32,
   /// Midpoint-displacement jitter of a [`HoldBurst::Lightning`] burst, as a
   /// fraction of each segment's length; ignored by the other kinds.
   ///
   /// Default `0.18`, the [`LightningSettings::default`] value (see
   /// `DEFAULT_JITTER` in `particles/lightning/effect.rs`).
   pub burst_jitter: f32,
   /// Radius of a [`HoldBurst::Glow`] at the start of the burst, as a multiple
   /// of the button's shorter side; ignored by the other kinds.
   ///
   /// Default `1.0` (`HOLD_GLOW_START`).
   pub burst_glow_from: f32,
   /// Radius of a [`HoldBurst::Glow`] at the end of the burst, as a multiple of
   /// the button's shorter side; ignored by the other kinds.
   ///
   /// At paint time this is clamped to at least [`Self::burst_glow_from`], so a
   /// pair that would shrink (or a negative one) paints a constant radius
   /// instead of a shrinking band.
   ///
   /// Default `2.2` (`HOLD_GLOW_END`).
   pub burst_glow_to: f32,
   /// Falloff softness of a [`HoldBurst::Glow`]; ignored by the other kinds.
   ///
   /// The shared fan keeps its hot-core ring at `0.15` of the radius and its
   /// inner ring at `0.45`, carrying `0.55` and `0.18` of the colour. This knob
   /// maps each interior ring fraction `r` to `r.powf(1.0 / softness)`; the rim
   /// and every alpha stay put. Values above `1.0` push the two interior rings
   /// outward, spreading the colour over a longer run to the transparent rim (a
   /// gentler falloff); values below `1.0` pull them in for a tighter, harder
   /// core. Exactly `1.0` reproduces the shared profile vertex for vertex.
   ///
   /// Default `1.0`.
   pub burst_glow_softness: f32,
}

impl Default for HoldSettings {
   fn default() -> Self {
      // The burst's strike knobs default to the effect's own, so a hold burst
      // paints exactly like the same `Lightning` built without those calls.
      let lightning = LightningSettings::default();
      Self {
         open: false,
         seconds: 1.0,
         fill_from: None,
         fill_to: None,
         burst: HoldBurst::Glow,
         burst_color: None,
         burst_intensity: 1.0,
         burst_ms: 300.0,
         burst_bolts: 1,
         burst_branch_depth: 1,
         burst_thickness: lightning.thickness,
         burst_jitter: lightning.jitter,
         burst_glow_from: HOLD_GLOW_START,
         burst_glow_to: HOLD_GLOW_END,
         burst_glow_softness: DEFAULT_GLOW_SOFTNESS,
      }
   }
}

impl HoldSettings {
   /// Knobs back to defaults; `open` is preserved (a reset must not close the window).
   pub fn reset(&mut self) {
      let open = self.open;
      *self = Self::default();
      self.open = open;
   }

   /// The sweep colour at `progress`: [`Self::fill_from`] alone when there is no
   /// [`Self::fill_to`], otherwise a gamma-space shift towards `fill_to`.
   pub(crate) fn fill_color(&self, accent: Color32, progress: f32) -> Color32 {
      let from = self.fill_from.unwrap_or(accent);
      match self.fill_to {
         Some(to) => from.lerp_to_gamma(to, progress.clamp(0.0, 1.0)),
         None => from,
      }
   }

   /// Burst length in seconds; `0.0` for a zero-length burst.
   pub(crate) fn burst_secs(&self) -> f32 {
      (self.burst_ms / 1000.0).max(0.0)
   }

   /// The [`Self::burst_glow_from`]..[`Self::burst_glow_to`] radius band, with
   /// both ends non-negative and `to` never below `from`.
   pub(crate) fn glow_radius_range(&self) -> (f32, f32) {
      let from = self.burst_glow_from.max(0.0);
      (from, self.burst_glow_to.max(from))
   }

   /// Whether a completed hold should start a burst at all.
   ///
   /// [`HoldBurst::Off`], a zero-length burst and zero intensity all paint
   /// nothing, so the widget must not keep the frame loop awake for them.
   pub(crate) fn burst_visible(&self) -> bool {
      self.burst != HoldBurst::Off && self.burst_secs() > 0.0 && self.burst_intensity > 0.0
   }

   /// Themed floating settings window; returns the window's outer `Response` when open.
   ///
   /// Window chrome plus a vertical scroll area around [`Self::body_ui`], so a
   /// viewport shorter than the controls scrolls instead of clipping them.
   pub fn show_window(&mut self, ctx: &Context) -> Option<egui::Response> {
      // Local copy — `settings_window` borrows `open` while the body borrows `self`.
      let mut open = self.open;
      let resp = settings_window(ctx, "Hold Settings", &mut open, |ui| {
         self.body_ui(ui)
      });
      self.open = open;
      resp
   }

   /// Draw the settings controls into `ui` — no window chrome.
   ///
   /// Render them in your own container (`egui::Window`, `SidePanel`, `ScrollArea`, …)
   /// instead of using [`Self::show_window`]. If that container can be shorter than the
   /// controls, wrap it in an `egui::ScrollArea`. This method never touches
   /// [`Self::open`].
   pub fn body_ui(&mut self, ui: &mut Ui) {
      let theme = begin_body(ui);

      ui.heading("Hold");
      ui.horizontal(|ui| {
         ui.label("Duration (s):");
         ui.add(Slider::new(&mut self.seconds, 0.2..=5.0));
      });

      ui.separator();
      ui.heading("Fill");
      ui.horizontal(|ui| {
         let mut theme_accent = self.fill_from.is_none();
         if ui.checkbox(&mut theme_accent, "Theme accent").changed() {
            self.fill_from = if theme_accent {
               None
            } else {
               Some(theme.colors.accent)
            };
         }
         if let Some(color) = self.fill_from.as_mut() {
            ui.color_edit_button_srgba(color);
         }
      });
      ui.horizontal(|ui| {
         let mut shifts = self.fill_to.is_some();
         if ui.checkbox(&mut shifts, "Shift to a second colour").changed() {
            self.fill_to = if shifts {
               Some(self.fill_from.unwrap_or(theme.colors.accent))
            } else {
               None
            };
         }
         if let Some(color) = self.fill_to.as_mut() {
            ui.color_edit_button_srgba(color);
         }
      });

      ui.separator();
      ui.heading("Burst");
      ui.horizontal(|ui| {
         ui.label("Kind:");
         for kind in [HoldBurst::Off, HoldBurst::Glow, HoldBurst::Lightning] {
            ui.selectable_value(&mut self.burst, kind, kind.to_str());
         }
      });
      if self.burst != HoldBurst::Off {
         ui.horizontal(|ui| {
            let mut same_as_fill = self.burst_color.is_none();
            if ui.checkbox(&mut same_as_fill, "Same as the fill").changed() {
               self.burst_color = if same_as_fill {
                  None
               } else {
                  Some(self.fill_from.unwrap_or(theme.colors.accent))
               };
            }
            if let Some(color) = self.burst_color.as_mut() {
               ui.color_edit_button_srgba(color);
            }
         });
         ui.horizontal(|ui| {
            ui.label("Intensity:");
            ui.add(Slider::new(&mut self.burst_intensity, 0.0..=1.0));
         });
         ui.horizontal(|ui| {
            ui.label("Duration (ms):");
            ui.add(Slider::new(&mut self.burst_ms, 80.0..=2000.0));
         });
         if self.burst == HoldBurst::Glow {
            ui.horizontal(|ui| {
               ui.label("Size from:");
               ui.add(Slider::new(&mut self.burst_glow_from, 0.2..=4.0))
                  .on_hover_text("Start radius as a multiple of the button's shorter side");
            });
            ui.horizontal(|ui| {
               ui.label("Size to:");
               ui.add(Slider::new(&mut self.burst_glow_to, 0.2..=6.0))
                  .on_hover_text("End radius as a multiple of the button's shorter side");
            });
            ui.horizontal(|ui| {
               ui.label("Softness:");
               ui.add(Slider::new(
                  &mut self.burst_glow_softness,
                  0.2..=3.0,
               ))
               .on_hover_text("1.0 reproduces the shared glow profile exactly");
            });
         }
         if self.burst == HoldBurst::Lightning {
            ui.horizontal(|ui| {
               ui.label("Bolts:");
               ui.add(Slider::new(&mut self.burst_bolts, 1..=5));
            });
            ui.horizontal(|ui| {
               ui.label("Branch depth:");
               ui.add(Slider::new(&mut self.burst_branch_depth, 0..=3));
            });
            ui.horizontal(|ui| {
               ui.label("Thickness (px):");
               ui.add(Slider::new(&mut self.burst_thickness, 0.5..=12.0));
            });
            ui.horizontal(|ui| {
               ui.label("Jitter:");
               ui.add(Slider::new(&mut self.burst_jitter, 0.0..=0.6))
                  .on_hover_text("Midpoint displacement as a fraction of segment length");
            });
         }
      }

      ui.add_space(theme.spacing.sm);
      if ui.button("Reset").clicked() {
         self.reset();
      }
   }
}
