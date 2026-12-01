//! A custom OS-window frame drawn with the installed [`Theme`].
//!
//! The themed counterpart of egui's `custom_window_frame` example
//! (<https://github.com/emilk/egui/blob/main/examples/custom_window_frame/src/main.rs>):
//! the same title bar, window controls and resize grips, but every colour is a
//! [`ThemeColors`](crate::theme::ThemeColors) slot, so a palette switch repaints the chrome on the
//! next frame.
//!
//! The other difference is input. A [`Modal`](crate::widgets::Modal) puts egui's modal layer in
//! front of the app and every widget below that layer stops receiving clicks — which would take the
//! window's own minimize / maximize / close controls with it. While a modal is open this helper
//! draws those controls on a layer above the modal layer instead, so the user can still work the
//! window they are being asked about.

use egui::viewport::ResizeDirection;
use egui::{
   Align, Align2, Area, Color32, Context, CornerRadius, CursorIcon, FontId, Frame, Id,
   InnerResponse, Layout, Margin, Order, Painter, PointerButton, Rect, Response, Role, Sense,
   Shape, Stroke, StrokeKind, Ui, UiBuilder, ViewportCommand, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::theme::Theme;

/// Draw `title`'s window chrome — title bar, minimize / maximize / close, resize grips — around
/// `add_contents`.
///
/// Use it as the root of an eframe app whose native decorations are off
/// (`ViewportBuilder::with_decorations(false)`), where `ui` is the whole window:
///
/// ```no_run
/// # use egui_elements::window_frame;
/// # fn demo(ui: &mut egui::Ui) {
/// window_frame(ui, "My app", |ui| {
///     ui.label("This is just the contents of the window.");
/// });
/// # }
/// ```
///
/// # Theme
///
/// Every colour is read from [`Theme::current`], never from `Visuals`, so the chrome follows the
/// installed palette: the bar is [`ThemeColors::title_bar`](crate::theme::ThemeColors::title_bar),
/// its divider and the frame stroke are `border`, the body sits on the theme's
/// [`window_frame`](crate::theme::Theme::window_frame) fill, and the controls use `hover` /
/// `highlight` / `error` with [`ThemeColors::ink_on`](crate::theme::ThemeColors::ink_on) for the
/// glyph. Heights, paddings and grip widths come from [`ThemeSpacing`](crate::theme::ThemeSpacing)
/// and [`Typography`](crate::theme::Typography), so the editor's spacing sliders move the chrome
/// too.
///
/// # While a modal is open
///
/// The controls are drawn on the first layer that sits above egui's modal layer (see
/// [`Context::memory`](egui::Memory::top_modal_layer) and
/// [`Memory::set_modal_layer`](egui::Memory::set_modal_layer)), which is what keeps them
/// clickable when a [`Modal`](crate::widgets::Modal) is up. Everything else in the frame — the
/// title bar's drag area and the resize grips — stays behind the modal, because moving or resizing
/// the window is not part of the dialog. A modal parked on [`Order::Debug`] leaves nothing above
/// it; the controls then stay where they are and the modal blocks them, as egui intends.
///
/// # Behaviour
///
/// - Dragging the title bar moves the window (`ViewportCommand::StartDrag`).
/// - Double-clicking it toggles maximize (`ViewportCommand::Maximized`).
/// - The three controls send `Minimized`, `Maximized` and `Close`.
/// - The grips around the frame send `ViewportCommand::BeginResize` for their edge or corner,
///   which is what makes an undecorated window resizable again.
///
/// The frame fills the space available in `ui`; the closure receives a child `Ui` inset by one
/// [`ThemeSpacing::lg`](crate::theme::ThemeSpacing::lg) step below the title bar.
pub fn window_frame<R>(
   ui: &mut Ui,
   title: impl Into<WidgetText>,
   add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
   let theme = Theme::current(ui.ctx());
   let title = title.into();
   let ctx = ui.ctx().clone();
   let id = ui.scope_id().with("egui_elements_window_frame");

   // The theme's window frame owns fill, stroke, corner radius and shadow; its margins belong to a
   // padded card, and here the title bar runs edge to edge instead.
   let frame = Frame {
      inner_margin: Margin::ZERO,
      outer_margin: Margin::ZERO,
      ..theme.window_frame
   };

   frame.show(ui, |ui| {
      let rect = ui.max_rect();
      ui.expand_to_include_rect(rect);
      #[cfg(test)]
      ui.ctx().data_mut(|d| {
         d.insert_temp(
            Id::unique("egui_elements_test_window_frame_rect"),
            rect,
         );
      });

      // Registered first: the title bar's drag area and the controls are added later, and a later
      // widget wins the pointer where the two overlap.
      resize_grips(ui, rect, id, &theme);

      let title_bar = Rect::from_min_size(rect.min, vec2(rect.width(), title_height(&theme)));
      let body = Rect::from_min_max(pos2(rect.min.x, title_bar.max.y), rect.max);
      let controls = controls_rect(title_bar, &theme);

      paint_title_bar(ui.painter(), title_bar, controls, &title, &theme);
      drag_area(ui, title_bar, id);
      window_controls(ui, &ctx, controls, id, &theme);

      let pad = theme.spacing.lg;
      let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body.shrink(pad)));
      let inner = add_contents(&mut body_ui);
      // Let the frame grow with its body when the host gives it less than it needs; inside a
      // full-window `ui` this is a no-op.
      ui.expand_to_include_rect(body_ui.min_rect());
      inner
   })
}

/// One line of body text plus the `sm` step above and below it.
fn title_height(theme: &Theme) -> f32 {
   theme.typography.normal + 2.0 * theme.spacing.sm
}

/// Diameter of a window control.
fn control_size(theme: &Theme) -> f32 {
   theme.spacing.xl
}

/// Gap between two window controls.
fn control_gap(theme: &Theme) -> f32 {
   theme.spacing.xs
}

/// Distance from the last control to the frame's edge.
fn control_inset(theme: &Theme) -> f32 {
   theme.spacing.sm
}

/// Where the three controls sit: right-aligned in the title bar, vertically centred.
fn controls_rect(title_bar: Rect, theme: &Theme) -> Rect {
   let size = control_size(theme);
   let cluster = vec2(3.0 * size + 2.0 * control_gap(theme), size);
   let right = title_bar.max.x - control_inset(theme);
   Rect::from_min_size(
      pos2(
         right - cluster.x,
         title_bar.center().y - size * 0.5,
      ),
      cluster,
   )
}

/// Title bar fill, divider and title text.
fn paint_title_bar(
   painter: &Painter,
   title_bar: Rect,
   controls: Rect,
   title: &WidgetText,
   theme: &Theme,
) {
   let colors = &theme.colors;
   let radius = theme.window_frame.corner_radius;
   let stroke = theme.window_frame.stroke.width.max(1.0);
   let inset = stroke.round() as u8;

   // Tuck the bar inside the frame's own 1px stroke so the border stays unbroken, and round only
   // the corners the bar actually reaches.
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
   painter.add(Shape::rect_filled(
      bar,
      bar_radius,
      colors.title_bar,
   ));
   painter.line_segment(
      [bar.left_bottom(), bar.right_bottom()],
      Stroke::new(stroke, colors.border),
   );

   // Keep a long title from running under the controls.
   let text_area = Rect::from_min_max(
      pos2(bar.min.x, bar.min.y),
      pos2(
         (controls.min.x - theme.spacing.sm).max(bar.min.x),
         bar.max.y,
      ),
   );
   painter.with_clip_rect(text_area).text(
      pos2(bar.min.x + theme.spacing.lg, bar.center().y),
      Align2::LEFT_CENTER,
      title.text(),
      FontId::proportional(theme.typography.normal),
      colors.text,
   );
}

/// Drag the window by its title bar; double-click toggles maximize.
fn drag_area(ui: &mut Ui, title_bar: Rect, id: Id) {
   let response = ui.interact(
      title_bar,
      id.with("title_bar"),
      Sense::click_and_drag(),
   );
   if response.double_clicked() {
      let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
      ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
   }
   if response.drag_started_by(PointerButton::Primary) {
      ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
   }
}

/// Minimize / maximize / close.
///
/// They are drawn in `ui` while no modal owns the input layer, and in an [`Area`] above the
/// modal layer while one does — that is the whole point of the helper, so the branch is the API.
fn window_controls(ui: &mut Ui, ctx: &Context, rect: Rect, id: Id, theme: &Theme) {
   match layer_above_modal(ctx) {
      Some(order) => {
         Area::new(id.with("controls"))
            .order(order)
            .fixed_pos(rect.min)
            .movable(false)
            .fade_in(false)
            .interactable(true)
            .show(ctx, |ui| controls_layer(ui, rect, theme));
      }
      None => controls_layer(ui, rect, theme),
   }
}

/// The controls row inside `rect`, right-aligned.
///
/// A scope, not a bare `new_child`: the row has to report its size back to the [`Area`] hosting
/// it, or the area stays a zero-sized point and nothing can be hit-tested there.
fn controls_layer(ui: &mut Ui, rect: Rect, theme: &Theme) {
   ui.scope_builder(
      UiBuilder::new().max_rect(rect).layout(Layout::right_to_left(Align::Center)),
      |ui| controls_row(ui, theme),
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
fn controls_row(ui: &mut Ui, theme: &Theme) {
   ui.spacing_mut().item_spacing.x = control_gap(theme);
   let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));

   if control(ui, Control::Close, "Close", theme).clicked() {
      ui.ctx().send_viewport_cmd(ViewportCommand::Close);
   }
   let maximize = if maximized {
      Control::Restore
   } else {
      Control::Maximize
   };
   let label = if maximized { "Restore" } else { "Maximize" };
   if control(ui, maximize, label, theme).clicked() {
      ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
   }
   if control(ui, Control::Minimize, "Minimize", theme).clicked() {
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
fn control(ui: &mut Ui, glyph: Control, label: &'static str, theme: &Theme) -> Response {
   let size = control_size(theme);
   let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
   let response = response.on_hover_cursor(CursorIcon::PointingHand);
   response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));

   let colors = &theme.colors;
   let hovered = response.hovered();
   let pressed = response.is_pointer_button_down_on();
   let active = hovered || pressed;
   let danger = glyph == Control::Close;

   let fill = match (danger, pressed, hovered) {
      (true, _, true) | (true, true, _) => colors.error,
      (_, true, _) => colors.highlight,
      (_, _, true) => colors.hover,
      _ => Color32::TRANSPARENT,
   };
   if fill != Color32::TRANSPARENT {
      ui.painter().rect_filled(
         rect,
         CornerRadius::same(theme.corner_radius),
         fill,
      );
   }

   let ink = if danger && active {
      colors.ink_on(colors.error)
   } else {
      colors.text
   };
   paint_glyph(ui.painter(), rect.shrink(size * 0.32), glyph, ink);

   #[cfg(test)]
   {
      // Read the response first: `clicked()` locks the context, and locking it inside
      // `data_mut` deadlocks the frame.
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

/// The eight grips around the frame. Without them an undecorated window cannot be resized by hand.
fn resize_grips(ui: &mut Ui, rect: Rect, id: Id, theme: &Theme) {
   let edge = theme.spacing.xs;
   let corner = edge * 2.0;
   let (left, right) = (rect.min.x, rect.max.x);
   let (top, bottom) = (rect.min.y, rect.max.y);

   let edges = [
      (
         ResizeDirection::North,
         Rect::from_min_max(pos2(left, top), pos2(right, top + edge)),
         CursorIcon::ResizeNorth,
         "north",
      ),
      (
         ResizeDirection::South,
         Rect::from_min_max(pos2(left, bottom - edge), pos2(right, bottom)),
         CursorIcon::ResizeSouth,
         "south",
      ),
      (
         ResizeDirection::West,
         Rect::from_min_max(pos2(left, top), pos2(left + edge, bottom)),
         CursorIcon::ResizeWest,
         "west",
      ),
      (
         ResizeDirection::East,
         Rect::from_min_max(pos2(right - edge, top), pos2(right, bottom)),
         CursorIcon::ResizeEast,
         "east",
      ),
   ];
   // Corners last: a later widget wins the pointer where the two overlap.
   let corners = [
      (
         ResizeDirection::NorthWest,
         Rect::from_min_size(pos2(left, top), vec2(corner, corner)),
         CursorIcon::ResizeNorthWest,
         "north_west",
      ),
      (
         ResizeDirection::NorthEast,
         Rect::from_min_size(pos2(right - corner, top), vec2(corner, corner)),
         CursorIcon::ResizeNorthEast,
         "north_east",
      ),
      (
         ResizeDirection::SouthWest,
         Rect::from_min_size(pos2(left, bottom - corner), vec2(corner, corner)),
         CursorIcon::ResizeSouthWest,
         "south_west",
      ),
      (
         ResizeDirection::SouthEast,
         Rect::from_min_size(
            pos2(right - corner, bottom - corner),
            vec2(corner, corner),
         ),
         CursorIcon::ResizeSouthEast,
         "south_east",
      ),
   ];

   for (direction, grip, cursor, name) in edges.into_iter().chain(corners) {
      let response = ui
         .interact(grip, id.with(("resize", name)), Sense::drag())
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
   use egui::{Event, FullOutput, Modifiers, PointerButton, Pos2, RawInput, ViewportId};

   fn themed_ctx() -> Context {
      let ctx = Context::default();
      let mut theme = Theme::new(ThemeKind::TokyoNight);
      theme.install(&ctx);
      ctx
   }

   /// One frame at an explicit `input.time` (no sleeps, no wall clock).
   fn frame(
      ctx: &Context,
      time: f64,
      events: Vec<Event>,
      mut body: impl FnMut(&mut Ui),
   ) -> FullOutput {
      let input = RawInput {
         events,
         time: Some(time),
         screen_rect: Some(Rect::from_min_size(
            pos2(0.0, 0.0),
            vec2(640.0, 480.0),
         )),
         ..Default::default()
      };
      let mut out = ctx.run_ui(input, |ui| body(ui));
      out.textures_delta.clear();
      out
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

   fn frame_rect(ctx: &Context) -> Rect {
      ctx.data(|d| d.get_temp(Id::unique("egui_elements_test_window_frame_rect")))
         .expect("window_frame records its rect")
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

      let bar_bottom = frame_rect(&ctx).top() + title_height(&Theme::current(&ctx));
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

   #[test]
   fn the_edge_grips_resize_the_window() {
      let ctx = themed_ctx();
      frame(&ctx, 0.0, vec![], draw);

      let rect = frame_rect(&ctx);
      let corner = pos2(rect.max.x - 2.0, rect.max.y - 2.0);
      let out = frame(&ctx, 0.1, vec![press(corner)], draw);

      assert!(
         commands(&out).iter().any(|command| matches!(
            command,
            ViewportCommand::BeginResize(ResizeDirection::SouthEast)
         )),
         "{:?}",
         commands(&out)
      );
   }

   #[test]
   fn the_title_bar_drags_and_maximizes_the_window() {
      let ctx = themed_ctx();
      frame(&ctx, 0.0, vec![], draw);

      let rect = frame_rect(&ctx);
      let grab = pos2(
         rect.center().x - 120.0,
         rect.top() + title_height(&Theme::current(&ctx)) * 0.5,
      );

      frame(&ctx, 0.1, vec![press(grab)], draw);
      let dragged = frame(
         &ctx,
         0.2,
         vec![Event::PointerMoved(grab + vec2(0.0, 40.0))],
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
