//! Space plays the Timeline even after a button or slider was clicked, as video editors do.
//! A control reached with Tab keeps Space, so keyboard users can still press it.

use egui::{Event, Id, Key};

/// Run before the frame's key routing: give up the focus a click left on a control when Space
/// is pressed. Text fields and open popups keep theirs.
pub(super) fn release_clicked_focus(ctx: &egui::Context, events: &[Event]) {
    let by_click = Id::unique("focus_came_from_a_click");
    let mut clicked: bool = ctx.data(|d| d.get_temp(by_click)).unwrap_or(false);
    for event in events {
        match event {
            Event::PointerButton { pressed: true, .. } => clicked = true,
            Event::Key { key: Key::Tab, pressed: true, .. } => clicked = false,
            Event::Key { key: Key::Space, pressed: true, repeat: false, modifiers, .. }
                if clicked && modifiers.is_none() && !ctx.text_edit_focused() && !egui::Popup::is_any_open(ctx) =>
            {
                if let Some(focused) = ctx.memory(|m| m.focused()) {
                    ctx.memory_mut(|m| m.surrender_focus(focused));
                }
            }
            _ => {}
        }
    }
    ctx.data_mut(|d| d.insert_temp(by_click, clicked));
}
