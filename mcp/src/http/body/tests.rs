//! Purpose: A paced body passes its frames through and fails only after silence.

use super::*;
use std::io;

use bytes::Bytes;
use http_body_util::BodyExt;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::time::advance;

const SILENCE: Duration = Duration::from_secs(30);

type Piece = Result<Frame<Bytes>, io::Error>;

/// A body whose pieces arrive when the test sends them.
struct Pieces(UnboundedReceiver<Piece>);

impl Body for Pieces {
    type Data = Bytes;
    type Error = io::Error;

    fn poll_frame(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Piece>> {
        self.0.poll_recv(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.0.is_closed()
    }

    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(7)
    }
}

fn paced() -> (UnboundedSender<Piece>, Paced<Pieces>) {
    let (sender, receiver) = unbounded_channel();
    (sender, Paced::new(Pieces(receiver), SILENCE))
}

#[tokio::test(start_paused = true)]
async fn a_slow_client_that_keeps_sending_is_not_cut_off() {
    let (sender, mut body) = paced();
    for _ in 0..3 {
        let send_late = async {
            advance(SILENCE * 2 / 3).await;
            sender
                .send(Ok(Frame::data(Bytes::from_static(b"piece"))))
                .unwrap();
        };
        let (frame, ()) = tokio::join!(body.frame(), send_late);
        assert_eq!(frame.unwrap().unwrap().into_data().unwrap(), "piece");
    }
}

#[tokio::test(start_paused = true)]
async fn silence_and_read_errors_fail_the_body() {
    let (sender, mut body) = paced();
    sender.send(Err(io::Error::other("reset"))).unwrap();

    assert_eq!(body.frame().await.unwrap().unwrap_err(), "reset");
    assert_eq!(
        body.frame().await.unwrap().unwrap_err(),
        "the client stopped sending the body"
    );
}

#[tokio::test]
async fn the_length_and_the_end_are_those_of_the_inner_body() {
    let (sender, body) = paced();
    assert_eq!(body.size_hint().exact(), Some(7));
    assert!(!body.is_end_stream());

    drop(sender);

    assert!(body.is_end_stream());
}
