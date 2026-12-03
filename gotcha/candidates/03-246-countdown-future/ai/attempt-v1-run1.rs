use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Countdown {
    remaining: u8,
    done: bool,
}

impl Countdown {
    pub fn new(remaining: u8) -> Self {
        Countdown {
            remaining,
            done: false,
        }
    }
}

impl Future for Countdown {
    type Output = u8;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();

        if this.done {
            return Poll::Ready(0);
        }

        if this.remaining == 0 {
            this.done = true;
            return Poll::Ready(0);
        }

        this.remaining -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
