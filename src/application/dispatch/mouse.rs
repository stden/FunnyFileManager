//! Purpose: turn panel-area mouse presses and scrolls into the actions they stand for.

use std::io::Write;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{backend::Backend, Terminal};

use crate::action::Action;
use crate::application::Redraw;
use crate::diagnostics::log_action;
use crate::models::{App, CommandLine, Overlay, ViewMode};
use crate::mouse::{PanelClicks, Target, Wheel};

use super::{dialog_mouse, dispatch_action, dispatch_key, panel_mouse};

/// Turn a mouse click into the action the thing under it would have taken.
///
/// Only the left button, and only on press: a release is the same gesture
/// arriving a second time, and acting on both would run every command twice.
///
/// A gesture is translated into the *action* it stands for — the wheel is
/// `cursor_up`, a double click is `open` — and dispatched the way that
/// action's key is, rather than into an effect of its own. That is what keeps
/// the mouse from becoming a second implementation of the program: a double
/// click runs exactly what Enter runs, including whatever guards and dialogs
/// Enter goes through. A key-bar cell is the one gesture that is a key: it
/// presses `F(n)` with the modifiers held, which is what its label says.
pub(in crate::application) fn dispatch_mouse<B: Backend + Write>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    mouse: MouseEvent,
    area: ratatui::layout::Rect,
    panel_clicks: &mut PanelClicks,
) -> Redraw {
    let wheel = Wheel::of(mouse.kind);
    if wheel.is_none() && mouse.kind != MouseEventKind::Down(MouseButton::Left) {
        return dispatch_pointer(terminal, app, mouse, panel_clicks);
    }
    let target = panel_mouse::hit(app, area, mouse.column, mouse.row);
    if overlay_consumes_mouse(terminal, app, mouse, target, panel_clicks) {
        return Redraw::Needed;
    }
    if let Some(wheel) = wheel {
        return dispatch_scroll(terminal, app, wheel, target, panel_clicks);
    }
    if app.view == ViewMode::Console {
        panel_clicks.reset();
        return Redraw::Unchanged;
    }
    if mouse.row == area.y {
        if let Some(heading) = crate::ui::heading_at(area, mouse.column) {
            panel_clicks.reset();
            app.set_menu(crate::menu::Menu::open(heading));
            return Redraw::Needed;
        }
    }
    log_action(&format!("Mouse click: {target:?}"));
    dispatch_target(terminal, app, target, mouse.modifiers, panel_clicks)
}

/// A release can end a dialog drag or preserve a pending double-click.
/// Only a change in dialog position needs a frame.
fn dispatch_pointer<B: Backend + Write>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    mouse: MouseEvent,
    clicks: &mut PanelClicks,
) -> Redraw {
    if app.overlay.is_active() {
        clicks.reset();
        let before = app.dialog_mouse.offset;
        dialog_mouse::dispatch_dialog_mouse(terminal, app, mouse);
        if app.dialog_mouse.offset != before {
            return Redraw::Needed;
        }
    } else if mouse.kind != MouseEventKind::Up(MouseButton::Left) {
        clicks.reset();
    }
    Redraw::Unchanged
}

fn overlay_consumes_mouse<B: Backend + Write>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    mouse: MouseEvent,
    target: Target,
    panel_clicks: &mut PanelClicks,
) -> bool {
    if !app.overlay.is_active() {
        return false;
    }
    panel_clicks.reset();
    let returns_to_panels = app.view == ViewMode::Panels
        && matches!(&app.overlay, Overlay::CommandLine(_))
        && mouse.kind == MouseEventKind::Down(MouseButton::Left)
        && matches!(target, Target::PanelRow { .. } | Target::Panel(_));
    if returns_to_panels {
        app.close_overlay();
        false
    } else {
        dialog_mouse::dispatch_dialog_mouse(terminal, app, mouse);
        true
    }
}

/// The wheel is a cursor move: over the console it scrolls the transcript,
/// over a panel it moves that panel's cursor — the tree's, the preview's or
/// the sessions list's when the panel is one of those.
fn dispatch_scroll<B: Backend + Write>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    wheel: Wheel,
    target: Target,
    panel_clicks: &mut PanelClicks,
) -> Redraw {
    let action = match wheel {
        Wheel::Up => Action::NavUp,
        Wheel::Down => Action::NavDown,
    };
    panel_clicks.reset();
    if app.view == ViewMode::Panels {
        let (Target::PanelRow { side, .. } | Target::Panel(side)) = target else {
            return Redraw::Unchanged;
        };
        app.active_panel = side;
    }
    dispatch_action(terminal, app, action);
    Redraw::Needed
}

fn dispatch_target<B: Backend + Write>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    target: Target,
    modifiers: KeyModifiers,
    panel_clicks: &mut PanelClicks,
) -> Redraw {
    match target {
        Target::FunctionKey(number) => {
            panel_clicks.reset();
            dispatch_key(terminal, app, KeyEvent::new(KeyCode::F(number), modifiers));
        }
        Target::PanelRow { side, row } => {
            panel_mouse::click_row(terminal, app, side, row, panel_clicks);
        }
        Target::Panel(side) => {
            panel_clicks.reset();
            app.active_panel = side;
        }
        Target::CommandLine => {
            panel_clicks.reset();
            app.set_overlay(Overlay::CommandLine(CommandLine::default()));
        }
        Target::Nothing => {
            panel_clicks.reset();
            return Redraw::Unchanged;
        }
    }
    Redraw::Needed
}
