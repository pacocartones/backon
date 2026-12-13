//! Probe: the labeled-block expansion of `#[backon(context = true)]` when the
//! body does leave early. `return x` becomes `break '__backon_attempt x`, and
//! `expr?` becomes a `match` that breaks with `Err(From::from(e))`.
#![allow(unused_parens, unused_labels)]

use std::cell::Cell;
use std::time::Duration;

fn parse(s: &str) -> Result<u32, &'static str> {
    s.parse().map_err(|_| "not a number")
}

fn no_retry(_: &String) -> bool {
    false
}

// Original body:
//     if text.is_empty() { return Err("empty".to_string()); }
//     let n = parse(&text)?;
//     Ok(n + value.get())
// `Cell` argument, the future must still be `Send`.
async fn early_async(value: Cell<u32>, text: String) -> Result<u32, String> {
    use ::backon::RetryableWithContext as _;
    let __backon_builder = (::backon::ExponentialBuilder::default)();
    let __backon_initial_context: (Cell<u32>, String) = (value, text);
    {
        let (__backon_context, __backon_result) =
            (|__backon_ctx: (Cell<u32>, String)| async move {
                let (value, text) = __backon_ctx;
                let __backon_result = '__backon_attempt: {
                    if text.is_empty() {
                        break '__backon_attempt Err("empty".to_string());
                    }
                    let n = match parse(&text) {
                        ::core::result::Result::Ok(v) => v,
                        ::core::result::Result::Err(e) => {
                            break '__backon_attempt ::core::result::Result::Err(
                                ::core::convert::From::from(e),
                            );
                        }
                    };
                    Ok(n + value.get())
                };
                ((value, text), __backon_result)
            })
            .retry(__backon_builder)
            .when(no_retry)
            .context(__backon_initial_context)
            .await;
        let _ = __backon_context;
        __backon_result
    }
}

// Original body:
//     let owned = value;
//     value = owned.to_uppercase();
//     if value == "STOP" { return Err("stopped".to_string()); }
//     let n = parse(&value)?;
//     Ok(n as usize + value.len())
// A context parameter moved away and assigned again, with early exits.
fn early_blocking(mut value: String) -> Result<usize, String> {
    use ::backon::BlockingRetryableWithContext as _;
    let __backon_builder = (::backon::ExponentialBuilder::default)();
    let __backon_initial_context: (String) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (String)| {
            let (mut value) = __backon_ctx;
            let __backon_result = '__backon_attempt: {
                let owned = value;
                value = owned.to_uppercase();
                if value == "STOP" {
                    break '__backon_attempt Err("stopped".to_string());
                }
                let n = match parse(&value) {
                    ::core::result::Result::Ok(v) => v,
                    ::core::result::Result::Err(e) => {
                        break '__backon_attempt ::core::result::Result::Err(
                            ::core::convert::From::from(e),
                        );
                    }
                };
                Ok(n as usize + value.len())
            };
            ((value), __backon_result)
        })
        .retry(__backon_builder)
        .when(no_retry)
        .context(__backon_initial_context)
        .call();
        let _ = __backon_context;
        __backon_result
    }
}

fn zero_delay() -> ::backon::ConstantBuilder {
    ::backon::ConstantBuilder::default()
        .with_delay(Duration::ZERO)
        .with_max_times(5)
}

// Original body:
//     value.set(value.get() + 1);
//     if value.get() < 3 { return Err(value.get()); }
//     let n = parse("x").map_err(|_| 99).or(Ok::<u32, u32>(value.get()))?;
//     Ok(n)
// Retried: each early `return` must hand the context back to the next attempt.
async fn counts_async(value: Cell<u32>) -> Result<u32, u32> {
    use ::backon::RetryableWithContext as _;
    let __backon_builder = (zero_delay)();
    let __backon_initial_context: (Cell<u32>) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (Cell<u32>)| async move {
            let (value) = __backon_ctx;
            let __backon_result = '__backon_attempt: {
                value.set(value.get() + 1);
                if value.get() < 3 {
                    break '__backon_attempt Err(value.get());
                }
                let n = match parse("x").map_err(|_| 99).or(Ok::<u32, u32>(value.get())) {
                    ::core::result::Result::Ok(v) => v,
                    ::core::result::Result::Err(e) => {
                        break '__backon_attempt ::core::result::Result::Err(
                            ::core::convert::From::from(e),
                        );
                    }
                };
                Ok(n)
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

fn counts_blocking(value: Cell<u32>) -> Result<u32, u32> {
    use ::backon::BlockingRetryableWithContext as _;
    let __backon_builder = (zero_delay)();
    let __backon_initial_context: (Cell<u32>) = (value);
    {
        let (__backon_context, __backon_result) = (|__backon_ctx: (Cell<u32>)| {
            let (value) = __backon_ctx;
            let __backon_result = '__backon_attempt: {
                value.set(value.get() + 1);
                if value.get() < 3 {
                    break '__backon_attempt Err(value.get());
                }
                Ok(value.get())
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

fn require_send(_: impl Send) {}

fn main() {
    require_send(early_async(Cell::new(1), String::from("2")));
    require_send(counts_async(Cell::new(0)));

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    assert_eq!(rt.block_on(early_async(Cell::new(1), String::from("2"))), Ok(3));
    assert_eq!(
        rt.block_on(early_async(Cell::new(1), String::new())),
        Err("empty".to_string())
    );
    assert_eq!(
        rt.block_on(early_async(Cell::new(1), String::from("x"))),
        Err("not a number".to_string())
    );
    assert_eq!(rt.block_on(counts_async(Cell::new(0))), Ok(3));

    assert_eq!(early_blocking(String::from("12")), Ok(14));
    assert_eq!(early_blocking(String::from("stop")), Err("stopped".to_string()));
    assert_eq!(
        early_blocking(String::from("abc")),
        Err("not a number".to_string())
    );
    assert_eq!(counts_blocking(Cell::new(0)), Ok(3));
}
