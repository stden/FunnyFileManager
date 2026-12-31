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
static ENGINE: OnceLock<Arc<Engine>> = OnceLock::new();

fn build_engine() -> io::Result<Arc<Engine>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    Ok(Arc::new(Engine {
        runtime,
        session: OnceCell::new(),
        pending: Mutex::default(),
    }))
}

fn engine(cell: &OnceLock<Arc<Engine>>) -> io::Result<&Arc<Engine>> {
    if let Some(existing) = cell.get() {
        return Ok(existing);
    }
    let built = build_engine()?;
    Ok(cell.get_or_init(|| built))
}

async fn add(engine: &Engine, root: String, input: AddTorrent<'static>) -> io::Result<String> {
    session::add(engine, root, input).await
}

async fn control(engine: &Engine, id: usize, pause: bool) -> io::Result<String> {
    session::control(engine, id, pause).await
}

pub(super) fn run(
    root: &Path,
    command: Tool,
    destination: Option<&Path>,
) -> io::Result<Vec<String>> {
    run_in(&ENGINE, root, command, destination)
}

fn run_in(
    cell: &OnceLock<Arc<Engine>>,
    root: &Path,
    command: Tool,
    destination: Option<&Path>,
) -> io::Result<Vec<String>> {
    let mut lines = vec![
        "torrent add <file.torrent|magnet> | pause <id> | resume <id> | torrent to refresh"
            .to_owned(),
    ];
    if cell.get().is_none() && matches!(command, Tool::Torrents) {
        lines.push("No downloads. Default destination: Desktop.".to_owned());
        return Ok(lines);
    }
    let eng = engine(cell)?;
    queue(eng, root, command, destination, &mut lines)?;
    if let Some(session) = eng.session.get() {
        lines.extend(report::snapshot(session));
    }
    Ok(lines)
}

fn queue(
    engine: &Arc<Engine>,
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
    engine: &Arc<Engine>,
    root: &Path,
    command: Tool,
    destination: Option<&Path>,
) -> io::Result<tokio::task::JoinHandle<io::Result<String>>> {
    let worker = Arc::clone(engine);
    Ok(match command {
        Tool::Add(value) => {
            let input = source(root, value)?;
            let folder = destination
                .ok_or_else(|| io::Error::other("Missing destination"))?
                .to_str()
                .ok_or_else(|| io::Error::other("Expected UTF-8 destination"))?;
            let target = folder.to_owned();
            engine
                .runtime
                .spawn(async move { add(&worker, target, input).await })
        }
        Tool::Pause(id) => engine
            .runtime
            .spawn(async move { control(&worker, id, true).await }),
        Tool::Resume(id) => engine
            .runtime
            .spawn(async move { control(&worker, id, false).await }),
        _ => return Err(io::Error::other("Invalid torrent request")),
    })
}

mod report;
mod session;
#[cfg(test)]
mod tests;
