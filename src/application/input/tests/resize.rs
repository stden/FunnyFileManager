//! A resize burst ends at the first event that can observe the new geometry.

use super::*;
use crate::application::event::next_event;

#[test]
fn resize_bursts_stop_before_commands_and_preserve_read_errors() -> io::Result<()> {
    let temp = TempDir::new()?;
    let mut app = app_at(temp.path());
    app.close_overlay();
    let mut input = BufferedInput::new(Queue(VecDeque::from([
        Ok(Event::Resize(90, 25)),
        Ok(Event::Resize(92, 26)),
        Ok(key(KeyCode::Down)),
        Ok(Event::Resize(96, 27)),
        Ok(Event::Resize(98, 28)),
        Err(io::Error::other("lost")),
    ])));
    assert_eq!(
        next_event(&mut input, &mut app, None)?,
        Some(Event::Resize(92, 26))
    );
    assert_eq!(input.read(&app)?, Some(key(KeyCode::Down)));
    assert_eq!(
        next_event(&mut input, &mut app, None)?,
        Some(Event::Resize(98, 28))
    );
    assert_eq!(input.read(&app).unwrap_err().to_string(), "lost");
    Ok(())
}

#[test]
fn resize_after_editor_text_keeps_both_boundaries() -> io::Result<()> {
    let temp = TempDir::new()?;
    let mut app = app_at(temp.path());
    let mut input = queued(text_events("ab").chain([
        Event::Resize(90, 25),
        Event::Resize(92, 26),
        key(KeyCode::Char('c')),
    ]));
    assert_eq!(input.read(&app)?, Some(Event::Paste("ab".to_owned())));
    assert_eq!(
        next_event(&mut input, &mut app, None)?,
        Some(Event::Resize(92, 26))
    );
    assert_eq!(input.read(&app)?, Some(key(KeyCode::Char('c'))));
    Ok(())
}

#[test]
fn long_resize_stream_yields_and_preserves_the_final_event() -> io::Result<()> {
    let temp = TempDir::new()?;
    let mut app = app_at(temp.path());
    let mut input = queued((1..=65).map(|height| Event::Resize(90, height)));
    assert_eq!(
        next_event(&mut input, &mut app, None)?,
        Some(Event::Resize(90, 64))
    );
    assert_eq!(
        next_event(&mut input, &mut app, None)?,
        Some(Event::Resize(90, 65))
    );
    assert_eq!(input.read(&app)?, None);
    Ok(())
}
