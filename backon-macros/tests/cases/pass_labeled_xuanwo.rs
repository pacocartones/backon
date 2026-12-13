//! Probe: what `#[backon(context = true)]` would expand to if the body were
//! pasted as on `main` but inside a labeled block, with each `return` and `?`
//! that leaves the attempt rewritten into a `break` out of that block.
//! The three cases from the review, written out by hand.
#![allow(unused_parens, unused_labels)]

use std::cell::Cell;

// Review case 1: no early exit, `Cell` argument, the future must be `Send`.
async fn retry_value(value: Cell<u32>) -> Result<u32, ()> {
    use ::backon::RetryableWithContext as _;
    let __backon_builder = (::backon::ExponentialBuilder::default)();
    let __backon_initial_context: (Cell<u32>) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (Cell<u32>)| async move {
            let (value) = __backon_ctx;
            let __backon_result = '__backon_attempt: { Ok(value.get()) };
            ((value), __backon_result)
        })
        .retry(__backon_builder)
        .context(__backon_initial_context)
        .await;
        let _ = __backon_context;
        __backon_result
    }
}

// Review case 2: move a context parameter away and assign it again, blocking.
fn retry_blocking(mut value: String) -> Result<usize, ()> {
    use ::backon::BlockingRetryableWithContext as _;
    let __backon_builder = (::backon::ExponentialBuilder::default)();
    let __backon_initial_context: (String) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (String)| {
            let (mut value) = __backon_ctx;
            let __backon_result = '__backon_attempt: {
                let owned = value;
                value = owned.to_uppercase();
                Ok(value.len())
            };
            ((value), __backon_result)
        })
        .retry(__backon_builder)
        .context(__backon_initial_context)
        .call();
        let _ = __backon_context;
        __backon_result
    }
}

// Review case 2, `async fn` form.
async fn retry_async(mut value: String) -> Result<usize, ()> {
    use ::backon::RetryableWithContext as _;
    let __backon_builder = (::backon::ExponentialBuilder::default)();
    let __backon_initial_context: (String) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (String)| async move {
            let (mut value) = __backon_ctx;
            let __backon_result = '__backon_attempt: {
                let owned = value;
                value = owned.to_uppercase();
                Ok(value.len())
            };
            ((value), __backon_result)
        })
        .retry(__backon_builder)
        .context(__backon_initial_context)
        .await;
        let _ = __backon_context;
        __backon_result
    }
}

// Review case 3: a `cfg`-disabled `return`, rewritten, then stripped with its statement.
async fn read(value: Cell<u32>) -> Result<u32, ()> {
    use ::backon::RetryableWithContext as _;
    let __backon_builder = (::backon::ExponentialBuilder::default)();
    let __backon_initial_context: (Cell<u32>) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (Cell<u32>)| async move {
            let (value) = __backon_ctx;
            let __backon_result = '__backon_attempt: {
                #[cfg(any())]
                break '__backon_attempt Err(());
                Ok(value.get())
            };
            ((value), __backon_result)
        })
        .retry(__backon_builder)
        .context(__backon_initial_context)
        .await;
        let _ = __backon_context;
        __backon_result
    }
}

fn require_send(_: impl Send) {}

fn main() {
    require_send(retry_value(Cell::new(42)));
    require_send(read(Cell::new(42)));
    assert_eq!(retry_blocking(String::from("abc")), Ok(3));

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    assert_eq!(rt.block_on(retry_value(Cell::new(42))), Ok(42));
    assert_eq!(rt.block_on(retry_async(String::from("abc"))), Ok(3));
    assert_eq!(rt.block_on(read(Cell::new(7))), Ok(7));
}
