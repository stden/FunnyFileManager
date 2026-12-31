//! Session lifecycle and torrent control operations.
use super::{io, AddTorrent, AddTorrentOptions, Arc, Duration, Engine, Session, SessionOptions};

pub(super) async fn add(
    engine: &Engine,
    root: String,
    input: AddTorrent<'static>,
) -> io::Result<String> {
    add_with_options(
        engine,
        root,
        input,
        Duration::from_secs(120),
        session_options(),
    )
    .await
}

fn session_options() -> SessionOptions {
    SessionOptions {
        disable_upload: true,
        disable_local_service_discovery: true,
        #[cfg(test)]
        dht: None,
        #[cfg(test)]
        disable_trackers: true,
        #[cfg(test)]
        persistence: None,
        #[cfg(test)]
        listen: None,
        ..SessionOptions::default()
    }
}

async fn add_with_options(
    engine: &Engine,
    root: String,
    input: AddTorrent<'static>,
    wait: Duration,
    session_opts: SessionOptions,
) -> io::Result<String> {
    let session = engine
        .session
        .get_or_try_init(|| Session::new_with_opts(root.clone().into(), session_opts))
        .await
        .map_err(|_error| io::Error::other("Could not start rqbit"))?;
    let options = AddTorrentOptions {
        output_folder: Some(root),
        ..AddTorrentOptions::default()
    };
    let result = tokio::time::timeout(wait, session.add_torrent(input, Some(options)))
        .await
        .map_err(|_error| io::Error::other("Torrent metadata timed out"))?
        .map_err(|_error| {
            io::Error::other("Cannot add torrent: check metadata, trackers and destination")
        })?;
    let handle = result.into_handle().ok_or(io::ErrorKind::InvalidData)?;
    Ok(format!("Managing torrent #{}", handle.id()))
}

pub(super) async fn control(engine: &Engine, id: usize, pause: bool) -> io::Result<String> {
    let session = engine
        .session
        .get()
        .ok_or_else(|| io::Error::other("No active session"))?;
    let handle = session
        .with_torrents(|items| {
            for (key, handle) in items {
                if key == id {
                    return Some(Arc::clone(handle));
                }
            }
            None
        })
        .ok_or_else(|| io::Error::other("Unknown torrent ID"))?;
    let outcome = if pause {
        session.pause(&handle).await
    } else {
        session.unpause(&handle).await
    };
    outcome.ok().ok_or(io::ErrorKind::Other)?;
    Ok(format!("Updated torrent #{id}"))
}

#[cfg(test)]
mod tests;
