use super::{
   Avatar, AvatarContent, AvatarVisuals, DEFAULT_GAP, DEFAULT_OVERLAP, DEFAULT_SIZE,
   DISABLED_ALPHA, INITIALS_MAX_WIDTH, INITIALS_RATIO, RING_RATIO,
};
use crate::motion::{Motion, animate_with};
use crate::theme::Theme;
use egui::{
   Align, Align2, Color32, CornerRadius, FontId, Id, Rect, Response, Role, Sense, Stroke, Ui, Vec2,
   Widget, WidgetInfo, pos2,
};

/// A horizontal stack of [`Avatar`]s that fans out while the pointer is over it.
///
/// The avatars overlap by [`overlap`](Self::overlap) of their diameter while collapsed and spread to
/// [`gap`](Self::gap) apart on hover; only the spacing animates, on the installed style's
/// `animation_time` unless [`motion`](Self::motion) overrides it.
///
/// The widget always reserves the **expanded** width and spreads the stack around a fixed centre, so a
/// neighbour never reflows and nothing paints outside the allocated rect. Hovering the empty margin
/// beside a collapsed stack does not open it; the pointer must be over the avatars themselves.
///
/// ```
/// # use egui::__run_test_ui;
/// # use egui_elements::widgets::{Avatar, AvatarGroup};
/// # __run_test_ui(|ui| {
/// let chains = [Avatar::initials("ETH"), Avatar::initials("ARB"), Avatar::initials("OP")];
/// ui.add(AvatarGroup::new(&chains).size(24.0));
/// # });
/// ```
#[must_use = "Avatar groups should be shown on a ui, e.g. `ui.add(AvatarGroup::new(&items))`"]
pub struct AvatarGroup<'a> {
   items: &'a [Avatar],
   size: Option<f32>,
   overlap: Option<f32>,
   gap: Option<f32>,
   align: Align,
   expand: bool,
   visuals: Option<AvatarVisuals>,
   motion: Option<Motion>,
   label: Option<String>,
}

impl<'a> AvatarGroup<'a> {
   /// A stack of `items`, left to right, with the rightmost avatar painted on top.
   pub fn new(items: &'a [Avatar]) -> Self {
      Self {
         items,
         size: None,
         overlap: None,
         gap: None,
         align: Align::Center,
         expand: true,
         visuals: None,
         motion: None,
         label: None,
      }
   }

   /// Diameter of one avatar in points. Default [`DEFAULT_SIZE`]; every other measurement is a ratio of it.
   pub fn size(mut self, size: f32) -> Self {
      self.size = Some(size);
      self
   }

   /// Share of the diameter hidden behind the next avatar while collapsed, `0.0..=0.95`.
   ///
   /// Default [`DEFAULT_OVERLAP`] (`0.31`); the expanded state is always a gap, never an overlap.
   pub fn overlap(mut self, overlap: f32) -> Self {
      self.overlap = Some(overlap);
      self
   }

   /// Space between two neighbours while expanded, as a share of the diameter. Default [`DEFAULT_GAP`].
   pub fn gap(mut self, gap: f32) -> Self {
      self.gap = Some(gap);
      self
   }

   /// Where the stack sits in the width it reserves.
   ///
   /// [`Align::Center`] (the default) spreads the stack around a fixed centre, like the reference;
   /// [`Align::Min`] pins the leftmost avatar and lets the fan grow rightwards, which is what a row with
   /// content after the group wants.
   pub fn align(mut self, align: Align) -> Self {
      self.align = align;
      self
   }

   /// Fan the stack out while the pointer is over it. Default `true`; `false` keeps it stacked.
   pub fn expand(mut self, expand: bool) -> Self {
      self.expand = expand;
      self
   }

   /// Replace the palette-derived colours.
   pub fn visuals(mut self, visuals: AvatarVisuals) -> Self {
      self.visuals = Some(visuals);
      self
   }

   /// How the stack fans out. Defaults to [`Motion::from_ui`]; [`Motion::instant`] makes it snap.
   pub fn motion(mut self, motion: Motion) -> Self {
      self.motion = Some(motion);
      self
   }

   /// Accessibility label for the whole group. Defaults to `"{n} avatars"`.
   pub fn label(mut self, label: impl Into<String>) -> Self {
      self.label = Some(label.into());
      self
   }
}

/// Everything the paint needs besides the items and the clock.
struct Stack {
   size: f32,
   overlap: f32,
   gap: f32,
   align: Align,
   visuals: AvatarVisuals,
}

impl Widget for AvatarGroup<'_> {
   fn ui(self, ui: &mut Ui) -> Response {
      let AvatarGroup {
         items,
         size,
         overlap,
         gap,
         align,
         expand,
         visuals,
         motion,
         label,
      } = self;

      let enabled = ui.is_enabled();
      let size = size.unwrap_or(DEFAULT_SIZE).max(1.0);
      let overlap = overlap.unwrap_or(DEFAULT_OVERLAP).clamp(0.0, 0.95);
      let gap = gap.unwrap_or(DEFAULT_GAP).max(0.0);
      let count = items.len();
      if count == 0 {
         return ui.allocate_response(Vec2::ZERO, Sense::hover());
      }

      let motion = motion.unwrap_or_else(|| Motion::from_ui(ui));
      let reserved = stack_width(size, count, step_at(size, overlap, gap, 1.0));
      let (rect, response) = ui.allocate_exact_size(Vec2::new(reserved, size), Sense::hover());

      // Hover is tested against the stack as it was painted on the previous frame: the reserved margin
      // beside a collapsed stack must not open it, and the gaps between expanded avatars must not close it.
      let key = Id::unique(("avatar-group", response.id));
      let shown = ui.ctx().data_mut(|data| *data.get_temp_mut_or_insert_with(key, || 0.0));
      let band = stack_width(size, count, step_at(size, overlap, gap, shown));
      let left = stack_left(rect, band, align);
      let over_stack = ui
         .ctx()
         .pointer_latest_pos()
         .is_some_and(|pointer| (left..=left + band).contains(&pointer.x));
      let fan = expand && enabled && response.hovered() && over_stack;
      let t = animate_with(
         ui,
         response.id,
         if fan { 1.0 } else { 0.0 },
         motion,
      );
      ui.ctx().data_mut(|data| data.insert_temp(key, t));

      if ui.is_rect_visible(rect) {
         let stack = Stack {
            size,
            overlap,
            gap,
            align,
            visuals: visuals
               .unwrap_or_else(|| AvatarVisuals::from_theme(Theme::colors_from_ctx(ui.ctx()))),
         };
         if enabled {
            paint(ui, rect, items, t, &stack);
         } else {
            ui.scope(|ui| {
               ui.multiply_opacity(DISABLED_ALPHA);
               paint(ui, rect, items, t, &stack);
            });
         }
      }

      let label = label.unwrap_or_else(|| format!("{count} avatars"));
      response.widget_info(|| WidgetInfo::labeled(Role::Image, enabled, &label));
      response
   }
}

/// Centre-to-centre distance between two neighbours at fan-out progress `t`.
fn step_at(size: f32, overlap: f32, gap: f32, t: f32) -> f32 {
   let collapsed = size * (1.0 - overlap);
   let expanded = size * (1.0 + gap);
   collapsed + (expanded - collapsed) * t
}

/// Total width of `count` avatars laid out `step` apart.
fn stack_width(size: f32, count: usize, step: f32) -> f32 {
   size + count.saturating_sub(1) as f32 * step
}

/// Left edge of a `width`-wide stack inside `rect` for `align`.
fn stack_left(rect: Rect, width: f32, align: Align) -> f32 {
   rect.left()
      + match align {
         Align::Min => 0.0,
         Align::Center => (rect.width() - width) * 0.5,
         Align::Max => rect.width() - width,
      }
}

/// Paint the stack, back to front, so the rightmost avatar and its ring sit on top.
fn paint(ui: &Ui, rect: Rect, items: &[Avatar], t: f32, stack: &Stack) {
   let Stack {
      size,
      overlap,
      gap,
      align,
      visuals,
   } = *stack;
   let step = step_at(size, overlap, gap, t);
   let left = stack_left(rect, stack_width(size, items.len(), step), align);
   let radius = size / 2.0;
   let ring = Stroke::new(RING_RATIO * size, visuals.ring);

   for (index, avatar) in items.iter().enumerate() {
      let center = pos2(
         left + radius + index as f32 * step,
         rect.center().y,
      );
      match &avatar.content {
         AvatarContent::Image(image) => {
            let avatar_rect = Rect::from_center_size(center, Vec2::splat(size));
            image
               .clone()
               .corner_radius(CornerRadius::same(u8::MAX))
               .paint_at(ui, avatar_rect);
         }
         AvatarContent::Initials(text) => {
            ui.painter().circle_filled(
               center,
               radius,
               avatar.plate.unwrap_or(visuals.fallback_fill),
            );
            if !text.is_empty() {
               ui.painter().text(
                  center,
                  Align2::CENTER_CENTER,
                  text,
                  FontId::proportional(initials_size(ui, text, size)),
                  avatar.ink.unwrap_or(visuals.fallback_text),
               );
            }
         }
      }
      // Inside the edge, so the avatar's own diameter is the widget's: the ring eats into the picture
      // exactly as the reference's does, and nothing paints outside the allocated rect.
      ui.painter().circle_stroke(center, (radius - ring.width * 0.5).max(0.0), ring);
   }
}

/// Initials font size, shrunk until the text fits the plate.
fn initials_size(ui: &Ui, text: &str, size: f32) -> f32 {
   let mut font = INITIALS_RATIO * size;
   let measured = ui.fonts_mut(|fonts| {
      fonts
         .layout_no_wrap(
            text.to_owned(),
            FontId::proportional(font),
            Color32::WHITE,
         )
         .size()
         .x
   });
   let widest = INITIALS_MAX_WIDTH * size;
   if measured > widest && measured > 0.0 {
      font *= widest / measured;
   }
   font
}
