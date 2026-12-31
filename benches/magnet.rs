//! Offline Criterion measurements with optional, one-shot, metadata-only profiling.
use criterion::{criterion_group, criterion_main, Criterion};
use funny_file_manager::command::{Command, Tool};
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, Magnet, Session, SessionOptions,
};
use std::{
    hint::black_box,
    io::{self, Write},
    time::{Duration, Instant},
};

const SAMPLE: &str = "magnet:?xt=urn:btih:0000000000000000000000000000000000000000&dn=Example";

fn profile(c: &mut Criterion) {
    let supplied = std::env::var("FFM_BENCH_MAGNET").ok();
    let uri = supplied.as_deref().unwrap_or(SAMPLE);
    let line = format!("torrent add {uri}");
    assert!(matches!(Command::parse(&line),Command::Tool(Tool::Add(value)) if value==uri));
    assert!(Magnet::parse(uri).is_ok_and(|m| m.as_id20().is_some()));
    c.bench_function("magnet/command", |b| {
        b.iter(|| Command::parse(black_box(&line)));
    });
    c.bench_function("magnet/parse", |b| b.iter(|| Magnet::parse(black_box(uri))));
    if supplied.is_some() && std::env::var("FFM_BENCH_METADATA").as_deref() == Ok("1") {
        let outcome =
            tokio::runtime::Runtime::new().and_then(|runtime| runtime.block_on(metadata(uri)));
        assert!(outcome.is_ok(), "Metadata profiling failed");
    }
}

async fn metadata(uri: &str) -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let (session, setup) = session(dir.path()).await?;
    measure(uri, &session, setup).await
}
async fn session(dir: &std::path::Path) -> io::Result<(std::sync::Arc<Session>, Duration)> {
    let options = SessionOptions {
        disable_upload: true,
        disable_local_service_discovery: true,
        ..SessionOptions::default()
    };
    let start = Instant::now();
    let session = Session::new_with_opts(dir.to_path_buf(), options)
        .await
        .map_err(|_error| io::Error::other("session initialization failed"))?;
    Ok((session, start.elapsed()))
}
async fn measure(uri: &str, session: &std::sync::Arc<Session>, setup: Duration) -> io::Result<()> {
    let request = AddTorrentOptions {
        list_only: true,
        ..AddTorrentOptions::default()
    };
    let started = Instant::now();
    let result = tokio::time::timeout(
        Duration::from_secs(30),
        session.add_torrent(AddTorrent::from_url(uri), Some(request)),
    )
    .await;
    let elapsed = started.elapsed();
    session.stop().await;
    let status = match result {
        Ok(Ok(AddTorrentResponse::ListOnly(meta)))
            if Magnet::parse(uri).is_ok_and(|m| m.as_id20() == Some(meta.info_hash)) =>
        {
            format!("verified {} metadata bytes", meta.torrent_bytes.len())
        }
        Err(_) => String::from("timeout"),
        _ => String::from("metadata unavailable or mismatched"),
    };
    summarize(setup, elapsed, &status)
}
fn summarize(setup: Duration, elapsed: Duration, status: &str) -> io::Result<()> {
    writeln!(
        io::stderr(),
        "setup_ms={} metadata_ms={} result={status}",
        setup.as_millis(),
        elapsed.as_millis()
    )?;
    if !status.starts_with("verified") {
        return Err(io::Error::other("No verified torrent metadata"));
    }
    Ok(())
}

fn input_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("magnet/input_bytes");
    for size in [128usize, 1024, 8192] {
        let uri = format!("{SAMPLE}{}", "x".repeat(size - SAMPLE.len()));
        let line = format!("torrent add {uri}");
        assert!(Magnet::parse(&uri).is_ok());
        group.throughput(criterion::Throughput::Bytes(
            u64::try_from(size).unwrap_or_default(),
        ));
        group.bench_function(criterion::BenchmarkId::new("command", size), |b| {
            b.iter(|| Command::parse(black_box(&line)));
        });
        group.bench_function(criterion::BenchmarkId::new("metadata", size), |b| {
            b.iter(|| Magnet::parse(black_box(&uri)));
        });
    }
    group.finish();
}

criterion_group!(benches, profile, input_sizes);
criterion_main!(benches);
