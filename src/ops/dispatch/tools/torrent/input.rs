//! Validate local metadata or a magnet before starting a session.
use super::{io, AddTorrent, Path};
use crate::fileload::{read_regular, Loaded};

pub(super) fn source(root: &Path, value: String) -> io::Result<AddTorrent<'static>> {
    if value.starts_with("magnet:") {
        if value.len() > 8192
            || !librqbit::Magnet::parse(&value).is_ok_and(|link| link.as_id20().is_some())
        {
            return Err(io::Error::other(
                "Invalid or oversized BitTorrent magnet link",
            ));
        }
        return Ok(AddTorrent::from_url(value));
    }
    let path = root.join(value);
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("torrent"))
    {
        return Err(io::Error::other(
            "Expected a .torrent file or BitTorrent magnet link",
        ));
    }
    match read_regular(&path, 16 * 1024 * 1024)? {
        Loaded::Bytes(bytes) if bytes.starts_with(b"d") => Ok(AddTorrent::from_bytes(bytes)),
        _ => Err(io::Error::other(
            "Expected regular torrent metadata up to 16 MiB",
        )),
    }
}
