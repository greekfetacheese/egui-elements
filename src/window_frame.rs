//! A custom OS-window frame drawn by [`WindowFrame`].
//!
//! The themed counterpart of egui's `custom_window_frame` example
//! (<https://github.com/emilk/egui/blob/main/examples/custom_window_frame/src/main.rs>):
//! the same title bar, window controls and resize grips, but every colour and metric comes from a
//! [`WindowFrameStyle`], so a host can restyle the chrome without touching this module.
//!
//! Two styles ship with it:
//!
//! - [`WindowFrameStyle::from_theme`] paints every colour from the installed [`Theme`], so a palette
//!   switch repaints the chrome on the next frame. This is what the bare [`window_frame`] helper uses.
//! - [`WindowFrameStyle::native`] is a desktop-like chrome: the title bar takes one of two fixed
//!   ramps (dark palettes get [`NATIVE_TITLE_BAR_DARK`], light ones [`NATIVE_TITLE_BAR_LIGHT`]), the
//!   card floats on a soft shadow and the grips are wide enough to aim at.
//!
//! # The shadow band
//!
//! A window shadow is drawn by the compositor *outside* the client area, and nothing this crate
//! paints outside the window surface is visible. [`WindowFrameStyle::native`] therefore reserves
//! [`WindowFrameStyle::shadow_margin`] points of transparent window around the card and paints the
//! shadow into that band: the window is bigger than it looks, and the shadow is real. Set
//! `shadow_margin` to `0.0` to paint edge to edge, where the shadow is clipped away.
//!
//! A maximized window drops the band, the shadow, the rounded corners and the grips, because the
//! window manager has already filled the screen.
//!
//! # Input
//!
//! - Dragging the title bar moves the window (`ViewportCommand::StartDrag`).
//! - Double-clicking it toggles maximize (`ViewportCommand::Maximized`).
//! - The three controls send `Minimized`, `Maximized` and `Close`.
//! - The grips around the card send `ViewportCommand::BeginResize` for their edge or corner, which
//!   is what makes an undecorated window resizable again.
//!
//! egui-winit ignores `StartDrag` while the window is unfocused (on X11 a drag taken without focus
//! holds the pointer grab for good), and a window launched from a terminal is routinely mapped
//! unfocused. A drag that starts on an unfocused window therefore asks for focus first and re-issues
//! the drag on the next frame, while the button is still down.
//!
//! A [`Modal`](crate::widgets::Modal) puts egui's modal layer in front of the app and every widget
//! below that layer stops receiving clicks — which would take the window's own minimize / maximize
//! / close controls with it. While a modal is open the controls are drawn on a layer above the modal
//! layer instead, so the user can still work the window they are being asked about.

use egui::viewport::ResizeDirection;
use egui::{
   Align, Align2, Area, Color32, Context, CornerRadius, CursorIcon, FontId, Frame, Id,
   InnerResponse, Layout, Margin, Order, Painter, PointerButton, Rect, Response, Role, Sense,
   Shadow, Stroke, StrokeKind, Ui, UiBuilder, ViewportCommand, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::gradient::Fill;
use crate::theme::Theme;

/// Title-bar ramp of the native look on a dark palette.
///
/// A near-black strip a few steps above the window body, lifted toward grey at the top. The pair is
/// fixed rather than read from the palette, so every dark theme gets the same bar.
pub const NATIVE_TITLE_BAR_DARK: Fill = Fill::vertical(
   Color32::from_rgb(0x2b, 0x2c, 0x31),
   Color32::from_rgb(0x22, 0x22, 0x26),
);

/// Title-bar ramp of the native look on a light palette.
pub const NATIVE_TITLE_BAR_LIGHT: Fill = Fill::vertical(
   Color32::from_rgb(0xfb, 0xfc, 0xfe),
   Color32::from_rgb(0xed, 0xef, 0xf3),
);

/// Blur of the native look's shadow, in points.
const NATIVE_SHADOW_BLUR: u8 = 26;

/// Drop of the native look's shadow, in points.
const NATIVE_SHADOW_OFFSET: i8 = 4;

/// Width of the native look's shadow band, in points.
///
/// Wide enough for the blur plus the drop, so no part of the shadow is clipped by the window edge.
const NATIVE_SHADOW_MARGIN: f32 = 30.0;

/// Every colour and metric [`WindowFrame`] paints with.
///
/// Public fields, so a host states only what it changes:
///
/// ```no_run
/// # use egui_elements::window_frame::WindowFrameStyle;
/// # fn style(theme: &egui_elements::Theme) -> WindowFrameStyle {
/// WindowFrameStyle {
///     title_fill: egui_elements::Fill::vertical(
///         egui::Color32::from_rgb(0x1b, 0x1f, 0x2b),
///         egui::Color32::from_rgb(0x16, 0x19, 0x24),
///     ),
///     ..WindowFrameStyle::native(theme)
/// }
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowFrameStyle {
   /// The card's own surface — what the whole app sits on, under the title bar.
   pub fill: Color32,
   /// The title strip's fill: one flat colour or a two-stop ramp.
   pub title_fill: Fill,
   /// Title text.
   pub title_color: Color32,
   /// Height of the title strip, in points.
   pub title_height: f32,
   /// Font size of the title.
   pub title_size: f32,
   /// Distance from the card's left edge to the title text.
   pub title_padding: f32,
   /// The card's outline, and the divider under the title strip.
   pub stroke: Stroke,
   /// Corner radius of the card, and of the title strip's top corners.
   pub corner_radius: CornerRadius,
   /// Painted outside the card, inside [`Self::shadow_margin`].
   pub shadow: Shadow,
   /// Transparent band kept between the card and the window's own edge.
   ///
   /// Must be at least the shadow's reach (`blur + offset`), or the window edge clips it. `0.0`
   /// paints the card edge to edge, where nothing outside it can be seen.
   pub shadow_margin: f32,
   /// Inset of the body below and beside the title strip.
   pub body_padding: f32,
   /// The three window controls.
   pub controls: WindowControlStyle,
   /// The eight resize grips.
   pub grips: ResizeGripStyle,
}

impl WindowFrameStyle {
   /// Every colour and metric from the installed theme.
   ///
   /// The title bar is [`ThemeColors::title_bar`](crate::theme::ThemeColors::title_bar), the card is
   /// [`Theme::window_frame`], and the controls and grips are sized from
   /// [`ThemeSpacing`](crate::theme::ThemeSpacing). No shadow band, so the frame paints edge to edge
   /// exactly as the window is.
   pub fn from_theme(theme: &Theme) -> Self {
      let colors = &theme.colors;
      let frame = theme.window_frame;

      Self {
         fill: frame.fill,
         title_fill: Fill::solid(colors.title_bar),
         title_color: colors.text,
         title_height: theme.typography.normal + 2.0 * theme.spacing.sm,
         title_size: theme.typography.normal,
         title_padding: theme.spacing.lg,
         stroke: frame.stroke,
         corner_radius: frame.corner_radius,
         shadow: frame.shadow,
         shadow_margin: 0.0,
         body_padding: theme.spacing.lg,
         controls: WindowControlStyle::from_theme(theme),
         grips: ResizeGripStyle::from_theme(theme),
      }
   }

   /// A desktop-like chrome: a fixed title ramp, a soft shadow and wide grips.
   ///
   /// Dark palettes take [`NATIVE_TITLE_BAR_DARK`] and light ones take [`NATIVE_TITLE_BAR_LIGHT`],
   /// so every palette of one lightness shares one title bar. The body, the outline and the
   /// controls still come from the theme.
   pub fn native(theme: &Theme) -> Self {
      let mut style = Self::from_theme(theme);
      style.title_fill = if theme.dark {
         NATIVE_TITLE_BAR_DARK
      } else {
         NATIVE_TITLE_BAR_LIGHT
      };
      style.shadow = Shadow {
         offset: [0, NATIVE_SHADOW_OFFSET],
         blur: NATIVE_SHADOW_BLUR,
         spread: 0,
         color: Color32::from_black_alpha(if theme.dark { 90 } else { 44 }),
      };
      style.shadow_margin = NATIVE_SHADOW_MARGIN;

      style
   }

   /// The same style with the chrome a maximized window does not need.
   ///
   /// A maximized window fills the screen: no band, no shadow, no rounded corners.
   fn maximized(self) -> Self {
      Self {
         shadow: Shadow::NONE,
         shadow_margin: 0.0,
         corner_radius: CornerRadius::ZERO,
         ..self
      }
   }
}

/// The three window controls: sizes, and the fills each state paints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowControlStyle {
   /// Side of one control's hit area, in points.
   pub size: f32,
   /// Gap between two controls.
   pub gap: f32,
   /// Distance from the card's right edge to the last control, and from the title strip's top.
   pub inset: f32,
   /// Corner radius of a control's hover fill.
   pub corner_radius: CornerRadius,
   /// Fill while the pointer is over the control.
   pub hover: Color32,
   /// Fill while the control is held.
   pub pressed: Color32,
   /// Fill while the close control is hovered or held.
   pub close: Color32,
   /// Glyph colour.
   pub ink: Color32,
   /// Glyph colour while the close control is active — the glyph sits on [`Self::close`].
   pub close_ink: Color32,
}

impl WindowControlStyle {
   /// Sizes from [`ThemeSpacing`](crate::theme::ThemeSpacing), colours from the palette's states.
   pub fn from_theme(theme: &Theme) -> Self {
      let colors = &theme.colors;

      Self {
         size: theme.spacing.xl,
         gap: theme.spacing.xs,
         inset: theme.spacing.sm,
         corner_radius: CornerRadius::same(theme.corner_radius),
         hover: colors.hover,
         pressed: colors.highlight,
         close: colors.error,
         ink: colors.text,
         close_ink: colors.ink_on(colors.error),
      }
   }

   /// Where the three controls sit: right-aligned in the title strip, vertically centred.
   fn rect(self, title_bar: Rect) -> Rect {
      let cluster = vec2(3.0 * self.size + 2.0 * self.gap, self.size);
      let right = title_bar.max.x - self.inset;

      Rect::from_min_size(
         pos2(
            right - cluster.x,
            title_bar.center().y - self.size * 0.5,
         ),
         cluster,
      )
   }
}

/// Thickness of the resize grips around the card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeGripStyle {
   /// Thickness of the four edge grips, measured inward from the card's edge.
   pub edge: f32,
   /// Side of the four corner grips, measured inward from the card's corner.
   pub corner: f32,
}

impl ResizeGripStyle {
   /// Both steps from [`ThemeSpacing`](crate::theme::ThemeSpacing): `sm` for an edge, `2 x sm` for
   /// a corner.
   ///
   /// Aiming at a 4-point border is not a gesture a user can repeat, so the grips are a whole
   /// spacing step wide.
   pub fn from_theme(theme: &Theme) -> Self {
      Self {
         edge: theme.spacing.sm,
         corner: 2.0 * theme.spacing.sm,
      }
   }
}

/// Draw `title`'s window chrome — title bar, minimize / maximize / close, resize grips — around
/// `add_contents`, from the installed theme.
///
/// Shorthand for `WindowFrame::new(title).show(ui, add_contents)`; see [`WindowFrame`] for the
/// styled builder and [`WindowFrameStyle`] for what a style controls.
///
/// ```no_run
/// # use egui_elements::window_frame;
/// # fn demo(ui: &mut egui::Ui) {
/// window_frame(ui, "My app", |ui| {
///     ui.label("This is just the contents of the window.");
/// });
/// # }
/// ```
pub fn window_frame<R>(
   ui: &mut Ui,
   title: impl Into<WidgetText>,
   add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
   WindowFrame::new(title).show(ui, add_contents)
}

/// A window frame, as a builder: `WindowFrame::new("Title").style(style).show(ui, ..)`.
///
/// Use it as the root of an eframe app whose native decorations are off
/// (`ViewportBuilder::with_decorations(false)`), where `ui` is the whole window.
#[derive(Clone, Debug)]
pub struct WindowFrame {
   title: WidgetText,
   style: Option<WindowFrameStyle>,
}

impl WindowFrame {
   /// A frame titled `title`, painted from the installed theme.
   pub fn new(title: impl Into<WidgetText>) -> Self {
      Self {
         title: title.into(),
         style: None,
      }
   }

   /// Paint with `style` instead of the theme's own chrome.
   pub fn style(mut self, style: WindowFrameStyle) -> Self {
      self.style = Some(style);
      self
   }

   /// Draw the frame around `add_contents`, filling the space available in `ui`.
   ///
   /// The closure receives a child `Ui` inset by [`WindowFrameStyle::body_padding`] below the title
   /// strip and on either side.
   pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
      let ctx = ui.ctx().clone();
      let theme = Theme::current(&ctx);
      let style = self.style.unwrap_or_else(|| WindowFrameStyle::from_theme(&theme));
      let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
      let style = if maximized { style.maximized() } else { style };

      let id = ui.scope_id().with("egui_elements_window_frame");
      let outer = ui.max_rect();
      // A band wider than the window would turn the card inside out; keep a quarter of the short
      // side for the body.
      let room = outer.width().min(outer.height()) * 0.25;
      let card = outer.shrink(style.shadow_margin.clamp(0.0, room.max(0.0)));

      let frame = Frame {
         inner_margin: Margin::ZERO,
         outer_margin: Margin::ZERO,
         fill: style.fill,
         stroke: style.stroke,
         corner_radius: style.corner_radius,
         shadow: style.shadow,
      };

      let mut card_ui = ui.new_child(UiBuilder::new().max_rect(card));
      frame.show(&mut card_ui, |ui| {
         // A Frame gives its content one stroke width less than it paints, so the painted card is
         // that content grown back by the stroke. Fill the content: the frame paints the whole card.
         let content = ui.max_rect();
         let card = content.expand(style.stroke.width);
         ui.expand_to_include_rect(content);
         #[cfg(test)]
         ui.ctx().data_mut(|d| {
            d.insert_temp(
               Id::unique("egui_elements_test_window_frame_rect"),
               (outer, card),
            );
         });

         let title_bar = Rect::from_min_size(card.min, vec2(card.width(), style.title_height));
         let controls = style.controls.rect(title_bar);

         paint_title_bar(
            ui.painter(),
            title_bar,
            controls,
            &self.title,
            &style,
         );
         // Registered in this order on purpose: the last widget wins the pointer where two overlap,
         // so the grips beat the title strip and the controls beat the corner grips.
         drag_area(ui, title_bar, id);
         if !maximized {
            // A maximized window has no border of its own to drag: the window manager owns the
            // screen edges.
            resize_grips(ui, outer, card, id, &style);
         }
         window_controls(ui, &ctx, controls, id, &style);

         let body = Rect::from_min_max(pos2(card.min.x, title_bar.max.y), content.max);
         let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body.shrink(style.body_padding)));
         let inner = add_contents(&mut body_ui);
         // Let the frame grow with its body when the host gives it less than it needs; inside a
         // full-window `ui` this is a no-op.
         ui.expand_to_include_rect(body_ui.min_rect());
         inner
      })
   }
}

/// Title-bar fill, divider and title text.
fn paint_title_bar(
   painter: &Painter,
   title_bar: Rect,
   controls: Rect,
   title: &WidgetText,
   style: &WindowFrameStyle,
) {
   let radius = style.corner_radius;
   let stroke = style.stroke.width.max(1.0);
   let inset = stroke.round() as u8;

   // Tuck the strip inside the card's own stroke so the outline stays unbroken, and round only the
   // corners the strip actually reaches.
   let bar = Rect::from_min_max(
      pos2(title_bar.min.x + stroke, title_bar.min.y + stroke),
      pos2(title_bar.max.x - stroke, title_bar.max.y),
   );
   let bar_radius = CornerRadius {
      nw: radius.nw.saturating_sub(inset),
      ne: radius.ne.saturating_sub(inset),
      sw: 0,
      se: 0,
   };
   style.title_fill.paint_rounded(painter, bar, bar_radius);
   painter.line_segment(
      [bar.left_bottom(), bar.right_bottom()],
      Stroke::new(stroke, style.stroke.color),
   );

   // Keep a long title from running under the controls.
   let text_area = Rect::from_min_max(
      pos2(bar.min.x, bar.min.y),
      pos2(
         (controls.min.x - style.title_padding).max(bar.min.x),
         bar.max.y,
      ),
   );
   painter.with_clip_rect(text_area).text(
      pos2(bar.min.x + style.title_padding, bar.center().y),
      Align2::LEFT_CENTER,
      title.text(),
      FontId::proportional(style.title_size),
      style.title_color,
   );
}

/// Drag the window by its title strip; double-click toggles maximize.
///
/// egui-winit drops `ViewportCommand::StartDrag` while the window is unfocused, so a drag that
/// starts there asks for focus and re-issues the drag on the next frame instead of being lost.
fn drag_area(ui: &mut Ui, title_bar: Rect, id: Id) {
   let pending_id = id.with("pending_drag");
   let response = ui.interact(
      title_bar,
      id.with("title_bar"),
      Sense::click_and_drag(),
   );

   if response.double_clicked() {
      let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));
      ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
   }

   let started = response.drag_started_by(PointerButton::Primary);
   if started {
      if ui.input(|input| input.focused) {
         ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
      } else {
         ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
         ui.ctx().data_mut(|d| d.insert_temp(pending_id, true));
      }
   }

   // Read the flag and the pointer before touching the data store: reading the context from inside
   // `data_mut` deadlocks the frame.
   let pending = ui.ctx().data(|d| d.get_temp::<bool>(pending_id)).unwrap_or(false);
   if pending && !started {
      let held = ui.input(|input| input.pointer.primary_down());
      if held {
         ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
      }
      ui.ctx().data_mut(|d| d.insert_temp(pending_id, false));
   }
}

/// Minimize / maximize / close.
///
/// They are drawn in `ui` while no modal owns the input layer, and in an [`Area`] above the modal
/// layer while one does — that is the whole point of the helper, so the branch is the API.
fn window_controls(ui: &mut Ui, ctx: &Context, rect: Rect, id: Id, style: &WindowFrameStyle) {
   match layer_above_modal(ctx) {
      Some(order) => {
         Area::new(id.with("controls"))
            .order(order)
            .fixed_pos(rect.min)
            .movable(false)
            .fade_in(false)
            .interactable(true)
            .show(ctx, |ui| controls_layer(ui, rect, style));
      }
      None => controls_layer(ui, rect, style),
   }
}

/// The controls row inside `rect`, right-aligned.
///
/// A scope, not a bare `new_child`: the row has to report its size back to the [`Area`] hosting it,
/// or the area stays a zero-sized point and nothing can be hit-tested there.
fn controls_layer(ui: &mut Ui, rect: Rect, style: &WindowFrameStyle) {
   ui.scope_builder(
      UiBuilder::new().max_rect(rect).layout(Layout::right_to_left(Align::Center)),
      |ui| controls_row(ui, style),
   );
}

/// The first layer order strictly above egui's modal layer, if a modal is up.
///
/// `Memory::top_modal_layer` reports the layer a modal registered on the *previous* frame, so the
/// controls step up one frame after the dialog appears.
fn layer_above_modal(ctx: &Context) -> Option<Order> {
   let modal = ctx.memory(|memory| memory.top_modal_layer())?;
   [
      Order::Background,
      Order::Middle,
      Order::Foreground,
      Order::Tooltip,
      Order::Debug,
   ]
   .into_iter()
   .find(|order| *order > modal.order)
}

/// The three controls, right to left: close, maximize / restore, minimize.
fn controls_row(ui: &mut Ui, style: &WindowFrameStyle) {
   ui.spacing_mut().item_spacing.x = style.controls.gap;
   let maximized = ui.input(|input| input.viewport().maximized.unwrap_or(false));

   if control(ui, Control::Close, "Close", style).clicked() {
      ui.ctx().send_viewport_cmd(ViewportCommand::Close);
   }
   let maximize = if maximized {
      Control::Restore
   } else {
      Control::Maximize
   };
   let label = if maximized { "Restore" } else { "Maximize" };
   if control(ui, maximize, label, style).clicked() {
      ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
   }
   if control(ui, Control::Minimize, "Minimize", style).clicked() {
      ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
   }
}

/// The glyph a control paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
   Minimize,
   Maximize,
   Restore,
   Close,
}

/// One control: a themed hit area with a painted glyph, labelled for screen readers.
fn control(ui: &mut Ui, glyph: Control, label: &'static str, style: &WindowFrameStyle) -> Response {
   let controls = style.controls;
   let (rect, response) =
      ui.allocate_exact_size(vec2(controls.size, controls.size), Sense::click());
   let response = response.on_hover_cursor(CursorIcon::PointingHand);
   response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));

   let hovered = response.hovered();
   let pressed = response.is_pointer_button_down_on();
   let active = hovered || pressed;
   let danger = glyph == Control::Close;

   let fill = match (danger, pressed, hovered) {
      (true, _, true) | (true, true, _) => controls.close,
      (_, true, _) => controls.pressed,
      (_, _, true) => controls.hover,
      _ => Color32::TRANSPARENT,
   };
   if fill != Color32::TRANSPARENT {
      ui.painter().rect_filled(rect, controls.corner_radius, fill);
   }

   let ink = if danger && active {
      controls.close_ink
   } else {
      controls.ink
   };
   paint_glyph(
      ui.painter(),
      rect.shrink(controls.size * 0.32),
      glyph,
      ink,
   );

   #[cfg(test)]
   {
      // Read the response first: `clicked()` locks the context, and locking it inside `data_mut`
      // deadlocks the frame.
      let clicked = response.clicked();
      ui.ctx().data_mut(|d| {
         d.insert_temp(
            Id::unique(("egui_elements_test_window_control", label)),
            (rect, hovered, clicked),
         );
      });
   }

   response
}

/// Paint `glyph` inside `box_rect` — line art, so the chrome does not depend on the host's fonts.
fn paint_glyph(painter: &Painter, box_rect: Rect, glyph: Control, ink: Color32) {
   let width = (box_rect.width() / 6.0).max(1.0);
   let stroke = Stroke::new(width, ink);
   match glyph {
      Control::Minimize => {
         painter.line_segment(
            [
               pos2(box_rect.left(), box_rect.center().y),
               pos2(box_rect.right(), box_rect.center().y),
            ],
            stroke,
         );
      }
      Control::Maximize => {
         painter.rect_stroke(
            box_rect,
            CornerRadius::same(2),
            stroke,
            StrokeKind::Inside,
         );
      }
      Control::Restore => {
         let offset = width * 1.5;
         let back = Rect::from_min_max(
            pos2(box_rect.left(), box_rect.top() + offset),
            pos2(box_rect.right() - offset, box_rect.bottom()),
         );
         let front = Rect::from_min_max(
            pos2(box_rect.left() + offset, box_rect.top()),
            pos2(box_rect.right(), box_rect.bottom() - offset),
         );
         painter.rect_stroke(
            back,
            CornerRadius::same(2),
            stroke,
            StrokeKind::Inside,
         );
         painter.rect_stroke(
            front,
            CornerRadius::same(2),
            stroke,
            StrokeKind::Inside,
         );
      }
      Control::Close => {
         painter.line_segment(
            [box_rect.left_top(), box_rect.right_bottom()],
            stroke,
         );
         painter.line_segment(
            [box_rect.right_top(), box_rect.left_bottom()],
            stroke,
         );
      }
   }
}

/// One resize grip: the edge it drags, the cursor it shows, and where it is hit-tested.
struct Grip {
   name: &'static str,
   direction: ResizeDirection,
   cursor: CursorIcon,
   rect: Rect,
}

/// The eight grips around the card.
///
/// The bands are measured from the window's own edge inward, so the transparent shadow band counts
/// as a grip: the pointer catches the border where a native window's invisible frame would be, not
/// 30 points inside it. Edges come first and corners last, because a later widget wins the pointer.
fn grips(outer: Rect, card: Rect, style: ResizeGripStyle) -> [Grip; 8] {
   let short = card.width().min(card.height()).max(1.0);
   let edge = style.edge.clamp(1.0, short * 0.5);
   let corner = style.corner.clamp(edge, short);
   let (left, right) = (outer.min.x, outer.max.x);
   let (top, bottom) = (outer.min.y, outer.max.y);
   let (card_left, card_right) = (card.min.x, card.max.x);
   let (card_top, card_bottom) = (card.min.y, card.max.y);

   [
      Grip {
         name: "north",
         direction: ResizeDirection::North,
         cursor: CursorIcon::ResizeNorth,
         rect: Rect::from_min_max(pos2(left, top), pos2(right, card_top + edge)),
      },
      Grip {
         name: "south",
         direction: ResizeDirection::South,
         cursor: CursorIcon::ResizeSouth,
         rect: Rect::from_min_max(
            pos2(left, card_bottom - edge),
            pos2(right, bottom),
         ),
      },
      Grip {
         name: "west",
         direction: ResizeDirection::West,
         cursor: CursorIcon::ResizeWest,
         rect: Rect::from_min_max(pos2(left, top), pos2(card_left + edge, bottom)),
      },
      Grip {
         name: "east",
         direction: ResizeDirection::East,
         cursor: CursorIcon::ResizeEast,
         rect: Rect::from_min_max(pos2(card_right - edge, top), pos2(right, bottom)),
      },
      Grip {
         name: "north_west",
         direction: ResizeDirection::NorthWest,
         cursor: CursorIcon::ResizeNorthWest,
         rect: Rect::from_min_max(
            pos2(left, top),
            pos2(card_left + corner, card_top + corner),
         ),
      },
      Grip {
         name: "north_east",
         direction: ResizeDirection::NorthEast,
         cursor: CursorIcon::ResizeNorthEast,
         rect: Rect::from_min_max(
            pos2(card_right - corner, top),
            pos2(right, card_top + corner),
         ),
      },
      Grip {
         name: "south_west",
         direction: ResizeDirection::SouthWest,
         cursor: CursorIcon::ResizeSouthWest,
         rect: Rect::from_min_max(
            pos2(left, card_bottom - corner),
            pos2(card_left + corner, bottom),
         ),
      },
      Grip {
         name: "south_east",
         direction: ResizeDirection::SouthEast,
         cursor: CursorIcon::ResizeSouthEast,
         rect: Rect::from_min_max(
            pos2(card_right - corner, card_bottom - corner),
            pos2(right, bottom),
         ),
      },
   ]
}

/// The grips around the frame. Without them an undecorated window cannot be resized by hand.
///
/// A maximized window has no border to drag: the window manager owns the screen edges.
fn resize_grips(ui: &mut Ui, outer: Rect, card: Rect, id: Id, style: &WindowFrameStyle) {
   for Grip {
      name,
      direction,
      cursor,
      rect,
   } in grips(outer, card, style.grips)
   {
      let response = ui
         .interact(rect, id.with(("resize", name)), Sense::drag())
         .on_hover_cursor(cursor);
      if response.drag_started() {
         ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(direction));
      }
   }
}

#[cfg(test)]
mod tests {
   use super::*;
   use crate::theme::ThemeKind;
   use crate::widgets::Modal;
   use egui::epaint::ClippedShape;
   use egui::{
      Event, FullOutput, Modifiers, PointerButton, Pos2, RawInput, Shape, ViewportId, ViewportInfo,
   };

   fn themed_ctx() -> Context {
      let ctx = Context::default();
      let mut theme = Theme::new(ThemeKind::TokyoNight);
      theme.install(&ctx);
      ctx
   }

   /// One frame at an explicit `input.time` (no sleeps, no wall clock).
   fn raw_input(time: f64, events: Vec<Event>) -> RawInput {
      RawInput {
         events,
         time: Some(time),
         screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(640.0, 480.0),
         )),
         ..Default::default()
      }
   }

   fn frame_with(ctx: &Context, input: RawInput, mut body: impl FnMut(&mut Ui)) -> FullOutput {
      let mut out = ctx.run_ui(input, |ui| body(ui));
      out.textures_delta.clear();
      out
   }

   fn frame(ctx: &Context, time: f64, events: Vec<Event>, body: impl FnMut(&mut Ui)) -> FullOutput {
      frame_with(ctx, raw_input(time, events), body)
   }

   /// The input of a window the window manager has not focused yet.
   fn unfocused(time: f64, events: Vec<Event>) -> RawInput {
      RawInput {
         focused: false,
         ..raw_input(time, events)
      }
   }

   /// The input of a window that is maximized.
   fn maximized(time: f64, events: Vec<Event>) -> RawInput {
      RawInput {
         viewports: [(
            ViewportId::ROOT,
            ViewportInfo {
               maximized: Some(true),
               ..Default::default()
            },
         )]
         .into_iter()
         .collect(),
         ..raw_input(time, events)
      }
   }

   fn press(pos: Pos2) -> Event {
      Event::PointerButton {
         pos,
         button: PointerButton::Primary,
         pressed: true,
         modifiers: Modifiers::NONE,
      }
   }

   fn release(pos: Pos2) -> Event {
      Event::PointerButton {
         pos,
         button: PointerButton::Primary,
         pressed: false,
         modifiers: Modifiers::NONE,
      }
   }

   fn move_to(pos: Pos2) -> Event {
      Event::PointerMoved(pos)
   }

   fn commands(out: &FullOutput) -> Vec<ViewportCommand> {
      out.viewport_output
         .get(&ViewportId::ROOT)
         .map(|viewport| viewport.commands.clone())
         .unwrap_or_default()
   }

   /// Every rect fill in the frame, descending into the nested `Shape::Vec` a shadowed frame paints.
   fn fills(shapes: &[ClippedShape]) -> Vec<Color32> {
      fn walk(shape: &Shape, out: &mut Vec<Color32>) {
         match shape {
            Shape::Rect(rect) => out.push(rect.fill),
            Shape::Vec(shapes) => {
               for shape in shapes {
                  walk(shape, out);
               }
            }
            _ => {}
         }
      }

      let mut out = Vec::new();
      for clipped in shapes {
         walk(&clipped.shape, &mut out);
      }
      out
   }

   /// Is a blurred rect — how epaint paints a shadow — among the shapes?
   fn has_shadow(shapes: &[ClippedShape]) -> bool {
      fn walk(shape: &Shape, found: &mut bool) {
         match shape {
            Shape::Rect(rect) if rect.blur_width > 0.0 => *found = true,
            Shape::Vec(shapes) => {
               for shape in shapes {
                  walk(shape, found);
               }
            }
            _ => {}
         }
      }

      let mut found = false;
      for clipped in shapes {
         walk(&clipped.shape, &mut found);
      }
      found
   }

   /// The window's rect and the card's rect, as the frame recorded them.
   fn frame_rects(ctx: &Context) -> (Rect, Rect) {
      ctx.data(|d| d.get_temp(Id::unique("egui_elements_test_window_frame_rect")))
         .expect("the window frame records its rects")
   }

   fn control_rect(ctx: &Context, label: &str) -> Rect {
      ctx.data(|d| {
         d.get_temp::<(Rect, bool, bool)>(Id::unique((
            "egui_elements_test_window_control",
            label,
         )))
      })
      .unwrap_or_else(|| panic!("the {label} control was never drawn"))
      .0
   }

   fn draw(ui: &mut Ui) {
      window_frame(ui, "Settings", |ui| {
         ui.label("body");
      });
   }

   #[test]
   fn the_chrome_is_painted_from_the_theme() {
      let ctx = themed_ctx();
      let theme = Theme::current(&ctx);

      let out = frame(&ctx, 0.0, vec![], draw);

      let painted = fills(&out.shapes);
      assert!(
         painted.contains(&theme.colors.title_bar),
         "no title-bar fill among {painted:?}"
      );
      assert!(
         painted.contains(&theme.window_frame.fill),
         "no window fill among {painted:?}"
      );
   }

   #[test]
   fn a_palette_switch_repaints_the_chrome() {
      let ctx = themed_ctx();
      frame(&ctx, 0.0, vec![], draw);
      let before = Theme::current(&ctx).colors.title_bar;

      Theme::new(ThemeKind::Wasp).install(&ctx);
      let after = Theme::current(&ctx).colors.title_bar;
      assert_ne!(
         before, after,
         "two palettes must disagree on title_bar for this test to mean anything"
      );

      let painted = fills(&frame(&ctx, 0.1, vec![], draw).shapes);
      assert!(
         painted.contains(&after),
         "stale title bar: {painted:?}"
      );
      assert!(!painted.contains(&before));
   }

   #[test]
   fn the_body_sits_below_the_title_bar() {
      let ctx = themed_ctx();
      let mut body_top = 0.0;
      frame(&ctx, 0.0, vec![], |ui| {
         window_frame(ui, "Settings", |ui| {
            body_top = ui.max_rect().top();
         });
      });

      let style = WindowFrameStyle::from_theme(&Theme::current(&ctx));
      let bar_bottom = frame_rects(&ctx).1.top() + style.title_height;
      assert!(
         body_top >= bar_bottom,
         "body starts at {body_top}, title bar ends at {bar_bottom}"
      );
   }

   #[test]
   fn the_controls_close_the_window() {
      let ctx = themed_ctx();
      frame(&ctx, 0.0, vec![], draw);

      let at = control_rect(&ctx, "Close").center();
      frame(&ctx, 0.1, vec![press(at)], draw);
      let out = frame(&ctx, 0.2, vec![release(at)], draw);

      assert!(
         commands(&out).contains(&ViewportCommand::Close),
         "{:?}",
         commands(&out)
      );
   }

   /// Every one of the eight grips must start its own resize. The top edge and the two top
   /// corners used to lose the pointer to the title strip's drag area, and the four edges were
   /// four points wide — so only the bottom-right corner was reachable in practice.
   #[test]
   fn every_grip_resizes_its_own_edge_or_corner() {
      let ctx = themed_ctx();
      frame(&ctx, 0.0, vec![], draw);
      let (outer, card) = frame_rects(&ctx);
      assert_eq!(
         outer, card,
         "the themed style paints edge to edge"
      );

      let centre = outer.center();
      let (left, right) = (outer.min.x, outer.max.x);
      let (top, bottom) = (outer.min.y, outer.max.y);
      let cases = [
         (
            "north",
            pos2(centre.x, top + 2.0),
            ResizeDirection::North,
         ),
         (
            "south",
            pos2(centre.x, bottom - 2.0),
            ResizeDirection::South,
         ),
         (
            "west",
            pos2(left + 2.0, centre.y),
            ResizeDirection::West,
         ),
         (
            "east",
            pos2(right - 2.0, centre.y),
            ResizeDirection::East,
         ),
         (
            "north west",
            pos2(left + 2.0, top + 2.0),
            ResizeDirection::NorthWest,
         ),
         (
            "north east",
            pos2(right - 2.0, top + 2.0),
            ResizeDirection::NorthEast,
         ),
         (
            "south west",
            pos2(left + 2.0, bottom - 2.0),
            ResizeDirection::SouthWest,
         ),
         (
            "south east",
            pos2(right - 2.0, bottom - 2.0),
            ResizeDirection::SouthEast,
         ),
      ];

      let mut time = 0.1;
      for (name, at, direction) in cases {
         let started = frame(&ctx, time, vec![press(at)], draw);
         assert!(
            commands(&started).contains(&ViewportCommand::BeginResize(direction)),
            "the {name} grip did not start a resize: {:?}",
            commands(&started)
         );
         frame(&ctx, time + 0.05, vec![release(at)], draw);
         time += 0.1;
      }
   }

   #[test]
   fn the_title_bar_drags_and_maximizes_the_window() {
      let ctx = themed_ctx();
      frame(&ctx, 0.0, vec![], draw);

      let (outer, _) = frame_rects(&ctx);
      let grab = pos2(outer.center().x - 120.0, outer.top() + 16.0);

      frame(&ctx, 0.1, vec![press(grab)], draw);
      let dragged = frame(
         &ctx,
         0.2,
         vec![move_to(grab + vec2(0.0, 40.0))],
         draw,
      );
      assert!(
         commands(&dragged).contains(&ViewportCommand::StartDrag),
         "a drag on the title bar must move the window: {:?}",
         commands(&dragged)
      );

      let mut out = None;
      for (time, event) in [
         (0.3, press(grab)),
         (0.35, release(grab)),
         (0.4, press(grab)),
         (0.45, release(grab)),
      ] {
         out = Some(frame(&ctx, time, vec![event], draw));
      }
      let out = out.expect("four frames were run");

      assert!(
         commands(&out).contains(&ViewportCommand::Maximized(true)),
         "a double click on the title bar must maximize: {:?}",
         commands(&out)
      );
   }

   /// egui-winit drops `StartDrag` while the window is unfocused — and on X11 a drag taken without
   /// focus holds the pointer grab for good. A window launched from a terminal is routinely mapped
   /// unfocused, so the first drag used to do nothing and the user had to click the window first.
   #[test]
   fn an_unfocused_window_takes_focus_before_it_drags() {
      let ctx = themed_ctx();
      frame_with(&ctx, unfocused(0.0, vec![]), draw);

      let (outer, _) = frame_rects(&ctx);
      let grab = pos2(outer.center().x - 120.0, outer.top() + 16.0);

      // A press does not move a `click_and_drag` widget on its own: the drag begins once the
      // pointer has travelled, which on an unfocused window is exactly the frame that used to be
      // dropped.
      frame_with(&ctx, unfocused(0.1, vec![press(grab)]), draw);
      let started = frame_with(
         &ctx,
         unfocused(0.2, vec![move_to(grab + vec2(0.0, 40.0))]),
         draw,
      );
      assert!(
         commands(&started).contains(&ViewportCommand::Focus),
         "the drag must ask for focus first: {:?}",
         commands(&started)
      );
      assert!(
         !commands(&started).contains(&ViewportCommand::StartDrag),
         "a drag sent while unfocused is dropped, not queued: {:?}",
         commands(&started)
      );

      // The window manager grants the focus; the button is still down, so the drag is re-issued.
      let resumed = frame_with(
         &ctx,
         raw_input(0.3, vec![move_to(grab + vec2(0.0, 80.0))]),
         draw,
      );
      assert!(
         commands(&resumed).contains(&ViewportCommand::StartDrag),
         "the drag must resume once the window has focus: {:?}",
         commands(&resumed)
      );
   }

   /// The two fixed ramps: one per lightness, so a palette switch on a dark theme keeps the bar.
   #[test]
   fn the_native_style_shares_one_title_bar_per_lightness() {
      let dark = Theme::new(ThemeKind::TokyoNight);
      let other_dark = Theme::new(ThemeKind::Wasp);
      let light = Theme::new(ThemeKind::WaspLight);
      assert!(
         dark.dark && other_dark.dark && !light.dark,
         "the fixture themes must split by lightness for this test to mean anything"
      );

      let dark_style = WindowFrameStyle::native(&dark);
      let light_style = WindowFrameStyle::native(&light);
      assert_eq!(dark_style.title_fill, NATIVE_TITLE_BAR_DARK);
      assert_eq!(
         WindowFrameStyle::native(&other_dark).title_fill,
         NATIVE_TITLE_BAR_DARK
      );
      assert_eq!(light_style.title_fill, NATIVE_TITLE_BAR_LIGHT);
      assert_ne!(dark_style.title_fill, light_style.title_fill);
      // The strip is not a palette slot ...
      assert_ne!(
         dark_style.title_fill,
         WindowFrameStyle::from_theme(&dark).title_fill,
         "the native strip must not be the theme's title_bar"
      );
      // ... while the body still follows the palette.
      assert_eq!(dark_style.fill, dark.window_frame.fill);
      assert_ne!(dark.window_frame.fill, light.window_frame.fill);
   }

   /// The shadow lives in the transparent band *inside* the window: epaint cannot paint outside
   /// the surface, so the card is inset by the band instead.
   #[test]
   fn the_native_style_keeps_its_shadow_inside_the_window() {
      let ctx = themed_ctx();
      let style = WindowFrameStyle::native(&Theme::current(&ctx));
      assert!(
         style.shadow_margin > 0.0,
         "the native style reserves a band"
      );

      let out = frame(&ctx, 0.0, vec![], |ui| {
         WindowFrame::new("Settings").style(style).show(ui, |ui| {
            ui.label("body");
         });
      });
      let (outer, card) = frame_rects(&ctx);

      assert_eq!(
         outer,
         Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, 480.0))
      );
      assert!(
         (card.min.x - (outer.min.x + style.shadow_margin)).abs() < 0.01,
         "the card starts {} in, expected {}",
         card.min.x - outer.min.x,
         style.shadow_margin
      );
      assert!(card.max.x < outer.max.x && card.max.y < outer.max.y);
      assert!(
         has_shadow(&out.shapes),
         "the band must carry a shadow"
      );
      assert!(fills(&out.shapes).contains(&style.fill));
   }

   #[test]
   fn a_maximized_window_is_framed_edge_to_edge() {
      let ctx = themed_ctx();
      let style = WindowFrameStyle::native(&Theme::current(&ctx));
      let frame_it = |ui: &mut Ui| {
         WindowFrame::new("Settings").style(style).show(ui, |ui| {
            ui.label("body");
         });
      };

      let out = frame_with(&ctx, maximized(0.0, vec![]), frame_it);
      let (outer, card) = frame_rects(&ctx);
      assert_eq!(
         card, outer,
         "a maximized window has no shadow band"
      );
      assert!(
         !has_shadow(&out.shapes),
         "a maximized window draws no shadow"
      );

      let corner = pos2(outer.max.x - 2.0, outer.max.y - 2.0);
      let pressed = frame_with(
         &ctx,
         maximized(0.1, vec![press(corner)]),
         frame_it,
      );
      assert!(
         !commands(&pressed)
            .iter()
            .any(|command| matches!(command, ViewportCommand::BeginResize(_))),
         "a maximized window has no grips: {:?}",
         commands(&pressed)
      );
   }

   /// The reason this helper exists: a modal owns the input layer, and every
   /// widget below it stops receiving clicks — the window's own controls must
   /// not be among them.
   #[test]
   fn a_modal_does_not_take_the_window_controls_with_it() {
      let ctx = themed_ctx();
      let mut open = true;
      let mut draw_with_modal = |ui: &mut Ui| {
         window_frame(ui, "Settings", |ui| {
            ui.label("body");
         });
         Modal::new("dialog", &mut open).heading("Delete this?").show(ui.ctx(), |ui| {
            ui.label("sure?");
         });
      };

      for time in 0..3 {
         frame(
            &ctx,
            f64::from(time),
            vec![],
            &mut draw_with_modal,
         );
      }

      let at = control_rect(&ctx, "Close").center();
      let layer = ctx
         .memory(|memory| memory.layer_id_at(at))
         .expect("the close control must stay hit-testable while a modal is open");
      let modal = ctx
         .memory(|memory| memory.top_modal_layer())
         .expect("the modal registered a modal layer");
      assert!(
         layer.order > modal.order,
         "controls sit on {:?}, the modal on {:?}",
         layer.order,
         modal.order
      );

      frame(&ctx, 3.0, vec![press(at)], &mut draw_with_modal);
      let out = frame(&ctx, 3.1, vec![release(at)], &mut draw_with_modal);

      assert!(
         commands(&out).contains(&ViewportCommand::Close),
         "the modal swallowed the click on the window's close control: {:?}",
         commands(&out)
      );
   }

   /// The control run: the elevated layer is only for the window controls.
   #[test]
   fn a_modal_still_blocks_the_window_body() {
      let ctx = themed_ctx();
      let mut open = true;
      // `Cell`s: the closure borrows both while it lives, and the assertions read them after.
      let clicked = std::cell::Cell::new(false);
      let body_rect = std::cell::Cell::new(Rect::ZERO);
      let mut draw_with_modal = |ui: &mut Ui| {
         window_frame(ui, "Settings", |ui| {
            clicked.set(clicked.get() | ui.add(egui::Button::new("body")).clicked());
            body_rect.set(ui.max_rect());
         });
         Modal::new("dialog", &mut open).heading("Delete this?").show(ui.ctx(), |ui| {
            ui.label("sure?");
         });
      };

      for time in 0..3 {
         frame(
            &ctx,
            f64::from(time),
            vec![],
            &mut draw_with_modal,
         );
      }

      let at = body_rect.get().left_top() + vec2(20.0, 10.0);
      frame(&ctx, 3.0, vec![press(at)], &mut draw_with_modal);
      frame(&ctx, 3.1, vec![release(at)], &mut draw_with_modal);

      assert!(
         !clicked.get(),
         "a modal must keep the window body non-interactive"
      );
   }
}
