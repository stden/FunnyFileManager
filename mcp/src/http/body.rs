//! Purpose: A request body that fails once its client has been silent too long.

use std::{
    fmt::Display,
    future::Future,
    pin::Pin,
    task::{ready, Context, Poll},
    time::Duration,
};

use bytes::Buf;
use hyper::body::{Body, Frame, SizeHint};
use tokio::time::{sleep, Instant, Sleep};

/// `inner`, allowed at most `silence` between two of its frames.
pub struct Paced<B> {
    inner: Pin<Box<B>>,
    silence: Duration,
    deadline: Pin<Box<Sleep>>,
}

impl<B> Paced<B> {
    pub fn new(inner: B, silence: Duration) -> Self {
        Self {
            inner: Box::pin(inner),
            silence,
            deadline: Box::pin(sleep(silence)),
        }
    }
}

impl<B> Body for Paced<B>
where
    B: Body,
    B::Data: Buf,
    B::Error: Display,
{
    type Data = B::Data;
    type Error = String;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<B::Data>, String>>> {
        if let Poll::Ready(frame) = self.inner.as_mut().poll_frame(cx) {
            let next = Instant::now() + self.silence;
            self.deadline.as_mut().reset(next);
            return Poll::Ready(frame.map(|frame| frame.map_err(|error| error.to_string())));
        }
        ready!(self.deadline.as_mut().poll(cx));
        Poll::Ready(Some(Err("the client stopped sending the body".to_owned())))
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

#[cfg(test)]
mod tests;
