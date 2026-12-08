//! Toast notifications — timed, stacked messages painted over the app.
//!
//! Two types cooperate:
//!
//! * [`Toast`] — a builder that **enqueues** one notification via [`Toast::show`].
//!   It takes only a `&Context`, so any callback that holds the context can fire
//!   one: a button handler, an input event, an async completion callback, …
//! * [`Toasts`] — the renderer. Call [`Toasts::new()`]`.render(ctx)` once per
//!   frame in your top-level `update`. Without that call, enqueued toasts
//!   accumulate silently and nothing is drawn.
//!
//! ```no_run
//! # use egui_elements::widgets::{ChipRole, Toast, Toasts};
//! # let ctx = egui::Context::default();
//! // Somewhere in your update loop:
//! Toasts::new().render(&ctx);
//!
//! // From any callback with access to the context:
//! Toast::new("Deploy complete")
//!    .tone(ChipRole::Success)
//!    .description("Rolled out to us-east-1")
//!    .show(&ctx);
//! ```
//!
//! Forked from <https://github.com/stephenberry/egui-elegance> (MIT OR
//! Apache-2.0, © Stephen Berry) and re-homed on this crate's
//! [`Theme`](crate::theme::Theme): the card, accent bar and text read the
//! installed palette, and the tone is a [`ChipRole`] — the semantic role enum
//! [`Chip`](crate::widgets::Chip) already uses, so a toast and a chip never
//! disagree about what "success" looks like.

mod toast;
mod toasts;

pub use toast::Toast;
pub use toasts::Toasts;

use std::collections::VecDeque;

use egui::{Color32, Id};

use crate::theme::Theme;
use crate::widgets::ChipRole;

/// How long the fade-out animation takes, in seconds. A toast disappears at
/// `birth + duration + FADE_OUT`.
const FADE_OUT: f64 = 0.20;
/// Default auto-dismiss duration, in seconds.
const DEFAULT_DURATION: f64 = 4.0;
/// Default stack cap: older toasts are dropped when it is exceeded.
const DEFAULT_MAX_VISIBLE: usize = 5;
/// Default width of a toast card, in points.
const DEFAULT_WIDTH: f32 = 320.0;
/// Vertical gap between stacked toasts, in points.
const STACK_GAP: f32 = 8.0;
/// Height of the optional "Clear all" pill, in points.
const CLEAR_ALL_HEIGHT: f32 = 26.0;
/// Gap between the "Clear all" pill and the nearest toast, in points.
const CLEAR_ALL_GAP: f32 = 6.0;
/// Stack size at or above which the "Clear all" pill becomes worth showing.
///
/// At a single toast the per-toast × is enough; the bulk-dismiss affordance
/// only earns its rendering cost once two or more pile up.
const CLEAR_ALL_THRESHOLD: usize = 2;

/// Temp-data key holding the queue, shared by the builder and the renderer.
fn storage_id() -> Id {
   Id::unique("egui_elements::toasts")
}

/// Accent bar colour for a semantic [`ChipRole`].
fn tone_accent(theme: &Theme, tone: ChipRole) -> Color32 {
   tone.color(&theme.colors)
}

/// The whole notification stack, stored in `Context` temp data.
#[derive(Clone, Default)]
struct ToastState {
   queue: VecDeque<ToastEntry>,
   next_id: u64,
}

/// One notification, with the clock the renderer advances it against.
#[derive(Clone)]
struct ToastEntry {
   id: u64,
   title: String,
   description: Option<String>,
   tone: ChipRole,
   /// Auto-dismiss duration in seconds. `None` = persistent.
   duration: Option<f64>,
   /// Context time when the toast was enqueued.
   birth: f64,
   /// Context time when the user clicked ×. Triggers an immediate fade-out.
   dismiss_start: Option<f64>,
   /// Total seconds the auto-dismiss timer has been frozen by the pointer
   /// hovering the toast (so the user can read or copy the text).
   hover_pause_total: f64,
   /// Context time when the current hover-pause started, or `None` when the
   /// pointer is not over this toast.
   hover_pause_started: Option<f64>,
}

impl ToastEntry {
   /// Total seconds the auto-dismiss timer is currently frozen, including any
   /// in-progress hover that hasn't been committed to `hover_pause_total`.
   fn current_pause(&self, now: f64) -> f64 {
      self.hover_pause_total + self.hover_pause_started.map(|t| (now - t).max(0.0)).unwrap_or(0.0)
   }

   /// Has the fade-out animation completed?
   fn is_expired(&self, now: f64) -> bool {
      if let Some(dismiss_start) = self.dismiss_start {
         return now >= dismiss_start + FADE_OUT;
      }
      if let Some(duration) = self.duration {
         return now >= self.birth + duration + self.current_pause(now) + FADE_OUT;
      }
      false
   }

   /// Returns `(alpha, is_animating, next_transition_time)`.
   ///
   /// Toasts appear at full opacity and fade out only. `is_animating` is true
   /// while the fade-out is in progress (the renderer repaints continuously
   /// during it). `next_transition_time` is `Some(t)` when the toast is still
   /// at full opacity and wants a single deferred repaint at `t` to start the
   /// fade-out.
   fn alpha_and_schedule(&self, now: f64) -> (f32, bool, Option<f64>) {
      // Fade-out: either an explicit dismiss, or past the (paused-shifted)
      // auto-dismiss instant.
      let fade_out_start = match self.dismiss_start {
         Some(dismiss_start) => Some(dismiss_start),
         None => self.duration.map(|duration| self.birth + duration + self.current_pause(now)),
      };

      match fade_out_start {
         Some(t0) if now >= t0 => {
            let progress = ((now - t0) / FADE_OUT).clamp(0.0, 1.0) as f32;
            (1.0 - progress, progress < 1.0, None)
         }
         // While hovered, the next transition slips forward (or jumps far
         // forward, if hover started during a fade and rescued alpha back to
         // 1.0). An already-scheduled repaint at `t0` is fine: next frame the
         // deadline is recomputed against the new total.
         Some(t0) => (1.0, false, Some(t0)),
         None => (1.0, false, None),
      }
   }
}
