//! Linear issue browser. F8 reads a key directly without typing it in a recorded command.
#[cfg(test)]
mod tests;

use super::{edit_active_line, motion_for, scroll_lines};
use crate::lineedit::LineEditor;
use crate::models::{
    services::linear::{Dialog, Field, Mode},
    App, Overlay,
};
use crossterm::event::{KeyCode, KeyModifiers};

fn escape(app: &mut App) {
    let Overlay::Linear(d) = &mut app.overlay else {
        return;
    };
    match d.mode {
        Mode::Edit { .. } if d.is_busy() => {}
        Mode::Connect | Mode::List => app.close_overlay(),
        _ => {
            d.mode = Mode::List;
            d.error = None;
        }
    }
}

pub(super) fn process(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if code == KeyCode::Esc {
        return escape(app);
    }
    let Overlay::Linear(d) = &mut app.overlay else {
        return;
    };
    if d.is_busy() {
        return;
    }
    let ctrl_v =
        matches!(code, KeyCode::Char('v' | 'V')) && modifiers.contains(KeyModifiers::CONTROL);
    match d.mode {
        Mode::Connect if code == KeyCode::F(8) || ctrl_v => {
            crate::ops::linear::connect_from_clipboard(app);
        }
        Mode::Connect => {}
        Mode::List if code == KeyCode::F(8) && d.error.is_some() => {
            crate::ops::linear::connect_from_clipboard(app);
        }
        Mode::List => browse(d, code),
        Mode::Detail { .. } => detail(d, code),
        Mode::Edit { .. } => edit(app, code, modifiers, ctrl_v),
    }
}

fn browse(d: &mut Dialog, code: KeyCode) {
    match code {
        KeyCode::F(3) | KeyCode::Enter if !d.issues.is_empty() => {
            d.mode = Mode::Detail { scroll: 0 }
        }
        KeyCode::F(4) => d.edit(),
        KeyCode::F(5) => d.list(d.page),
        KeyCode::F(6) if d.next.is_some() => d.list(d.page.saturating_add(1)),
        KeyCode::F(7) if d.page > 0 => d.list(d.page.saturating_sub(1)),
        _ => {
            if let Some(motion) = motion_for(code) {
                scroll_lines(&mut d.selected, d.issues.len(), motion);
            }
        }
    }
}

fn detail(d: &mut Dialog, code: KeyCode) {
    if code == KeyCode::F(4) {
        d.edit();
        return;
    }
    if let (Mode::Detail { scroll }, Some(motion), Some(issue)) =
        (&mut d.mode, motion_for(code), d.issues.get(d.selected))
    {
        // Even a single Markdown line can wrap onto many rows. Rendering
        // clamps this upper bound to the rows visible at the current width.
        scroll_lines(scroll, issue.description.len(), motion);
    }
}

fn edit(app: &mut App, code: KeyCode, modifiers: KeyModifiers, ctrl_v: bool) {
    let Overlay::Linear(d) = &mut app.overlay else {
        return;
    };
    let Mode::Edit {
        description, field, ..
    } = &mut d.mode
    else {
        return;
    };
    match code {
        KeyCode::F(2) => d.save(),
        KeyCode::Tab | KeyCode::BackTab => {
            *field = match field {
                Field::Title => Field::Description,
                Field::Description => Field::Title,
            }
        }
        KeyCode::Enter if *field == Field::Description => description.insert_char('\n'),
        _ if ctrl_v || (code == KeyCode::Insert && modifiers.contains(KeyModifiers::SHIFT)) => {
            if let Some(text) = app
                .clipboard
                .backend_mut()
                .and_then(|c| c.get_native().ok())
            {
                paste(app, &text);
            }
        }
        _ => edit_active_line(app, code, modifiers, active),
    }
}

fn active(overlay: &mut Overlay) -> Option<&mut LineEditor> {
    let Overlay::Linear(d) = overlay else {
        return None;
    };
    let Mode::Edit {
        title,
        description,
        field,
    } = &mut d.mode
    else {
        return None;
    };
    Some(match field {
        Field::Title => title,
        Field::Description => description,
    })
}

pub(in crate::popup) fn paste(app: &mut App, text: &str) {
    let Overlay::Linear(d) = &mut app.overlay else {
        return;
    };
    if d.is_busy() {
        return;
    }
    if text.trim().starts_with("lin_api_") {
        d.error = Some("API key ignored. Clear the clipboard before editing.".into());
        return;
    }
    if let Mode::Edit {
        title,
        description,
        field,
    } = &mut d.mode
    {
        match field {
            Field::Title => title.insert_str(&crate::popup::text_field::one_line(text)),
            Field::Description => {
                description.insert_str(&text.replace("\r\n", "\n").replace('\r', "\n"));
            }
        }
    }
}
