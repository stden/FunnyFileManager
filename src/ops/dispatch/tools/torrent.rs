//! An in-process rqbit session. Only explicit add starts the network worker.
use crate::command::Tool;
mod input;
use input::source;
use librqbit::{AddTorrent, AddTorrentOptions, Session, SessionOptions};
use std::{
    io,
    path::Path,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};
use tokio::{runtime::Runtime, sync::OnceCell};

struct Engine {
    runtime: Runtime,
    session: OnceCell<Arc<Session>>,
    pending: Mutex<Vec<tokio::task::JoinHandle<io::Result<String>>>>,
}
static ENGINE: OnceLock<Engine> = OnceLock::new();

fn engine() -> io::Result<&'static Engine> {
    if let Some(engine) = ENGINE.get() {
        return Ok(engine);
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    Ok(ENGINE.get_or_init(|| Engine {
        runtime,
        session: OnceCell::new(),
        pending: Mutex::default(),
    }))
}

async fn add(engine: &Engine, root: String, input: AddTorrent<'static>) -> io::Result<String> {
    let options = SessionOptions {
        disable_upload: true,
        disable_local_service_discovery: true,
        ..SessionOptions::default()
    };
    let session = engine
        .session
        .get_or_try_init(|| Session::new_with_opts(root.clone().into(), options))
        .await
        .map_err(|_error| io::Error::other("Could not start rqbit"))?;
    let options = AddTorrentOptions {
        output_folder: Some(root),
        ..AddTorrentOptions::default()
    };
    let result = tokio::time::timeout(
        Duration::from_secs(120),
        session.add_torrent(input, Some(options)),
    )
    .await
    .map_err(|_error| io::Error::other("Torrent metadata timed out"))?
    .map_err(|_error| {
        io::Error::other("Cannot add torrent: check metadata, trackers and destination")
    })?;
    let handle = result
        .into_handle()
        .ok_or_else(|| io::Error::other("No download handle"))?;
    Ok(format!("Managing torrent #{}", handle.id()))
}

async fn control(engine: &Engine, id: usize, pause: bool) -> io::Result<String> {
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
    if pause {
        session.pause(&handle).await
    } else {
        session.unpause(&handle).await
    }
    .map_err(|_error| io::Error::other("Cannot change torrent state"))?;
    Ok(format!("Updated torrent #{id}"))
}

pub(super) fn run(
    root: &Path,
    command: Tool,
    destination: Option<&Path>,
) -> io::Result<Vec<String>> {
    let mut lines = vec![
        "torrent add <file.torrent|magnet> | pause <id> | resume <id> | torrent to refresh"
            .to_owned(),
    ];
    if ENGINE.get().is_none() && matches!(command, Tool::Torrents) {
        lines.push("No downloads. Default destination: Desktop.".to_owned());
        return Ok(lines);
    }
    let engine = engine()?;
    queue(engine, root, command, destination, &mut lines)?;
    if let Some(session) = engine.session.get() {
        lines.extend(report::snapshot(session));
    }
    Ok(lines)
}

fn queue(
    engine: &'static Engine,
    root: &Path,
    command: Tool,
    destination: Option<&Path>,
    lines: &mut Vec<String>,
) -> io::Result<()> {
    let mut jobs = engine
        .pending
        .lock()
        .map_err(|_error| io::Error::other("Torrent queue unavailable"))?;
    drain(engine, &mut jobs, lines)?;
    if !matches!(command, Tool::Torrents) {
        if jobs.len() >= 8 {
            return Err(io::Error::other("Too many pending torrent requests"));
        }
        jobs.push(submit(engine, root, command, destination)?);
        if let Some(dir) = destination {
            lines.push(format!("Download folder: {}", dir.display()));
        }
    }
    lines.push(format!(
        "Pending requests: {} | downloads stop when FFM exits",
        jobs.len()
    ));
    drop(jobs);
    Ok(())
}
fn drain(
    engine: &Engine,
    jobs: &mut Vec<tokio::task::JoinHandle<io::Result<String>>>,
    lines: &mut Vec<String>,
) -> io::Result<()> {
    let mut index = 0;
    while index < jobs.len() {
        if jobs
            .get(index)
            .is_some_and(tokio::task::JoinHandle::is_finished)
        {
            let result = engine
                .runtime
                .block_on(jobs.swap_remove(index))
                .map_err(io::Error::other)?;
            lines.push(result.unwrap_or_else(|error| error.to_string()));
        } else {
            index += 1;
        }
    }
    Ok(())
}
fn submit(
    engine: &'static Engine,
    root: &Path,
    command: Tool,
    destination: Option<&Path>,
) -> io::Result<tokio::task::JoinHandle<io::Result<String>>> {
    Ok(match command {
        Tool::Add(value) => {
            let input = source(root, value)?;
            let folder = destination
                .ok_or_else(|| io::Error::other("Missing destination"))?
                .to_str()
                .ok_or_else(|| io::Error::other("Expected UTF-8 destination"))?;
            engine.runtime.spawn(add(engine, folder.to_owned(), input))
        }
        Tool::Pause(id) => engine.runtime.spawn(control(engine, id, true)),
        Tool::Resume(id) => engine.runtime.spawn(control(engine, id, false)),
        _ => return Err(io::Error::other("Invalid torrent request")),
    })
}

mod report;
#[cfg(test)]
mod tests;
