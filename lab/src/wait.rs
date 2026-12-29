use std::pin::pin;
use std::task::{Context, Poll, Waker};

// looks once and doesn't wait, because wgpu's answers are already finished
pub fn wait<T>(answer: impl Future<Output = T>) -> T {
    let mut context = Context::from_waker(Waker::noop());

    let Poll::Ready(value) = pin!(answer).poll(&mut context) else {
        panic!("failed to wait for the gpu");
    };

    value
}
