use core::time::Duration;

use crate::BlockingSleeper;
use crate::Sleeper;

/// A no_std async sleeper based on the embassy framework (https://embassy.dev)
#[derive(Clone, Copy, Debug, Default)]
pub struct EmbassySleeper;

impl Sleeper for EmbassySleeper {
    type Sleep = embassy_time::Timer;

    fn sleep(&self, dur: Duration) -> Self::Sleep {
        embassy_time::Timer::after(to_embassy_duration(dur))
    }
}

impl BlockingSleeper for EmbassySleeper {
    fn sleep(&self, dur: Duration) {
        embassy_time::block_for(to_embassy_duration(dur));
    }
}

/// Converts to embassy ticks from microseconds, as whole milliseconds turned
/// any delay below 1 ms into no wait at all. The product goes through `u128`
/// because microseconds times the tick rate can overflow `u64` while the tick
/// count still fits. Rounds up, as `embassy_time::Duration::from_micros` does.
fn to_embassy_duration(dur: Duration) -> embassy_time::Duration {
    let ticks = dur
        .as_micros()
        .saturating_mul(u128::from(embassy_time::TICK_HZ))
        .div_ceil(1_000_000);
    embassy_time::Duration::from_ticks(u64::try_from(ticks).unwrap_or(u64::MAX))
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    extern crate std;

    use core::future::Future;
    use core::pin::pin;
    use core::task::{Context, Waker};
    use core::time::Duration;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    use crate::BlockingRetryable;
    use crate::BlockingSleeper;
    use crate::ConstantBuilder;
    use crate::Retryable;
    use crate::Sleeper;

    use super::EmbassySleeper;

    const DELAY: Duration = Duration::from_millis(20);
    const MAX_TIMES: usize = 2;

    #[tokio::test]
    async fn test_async_retry_sleeps_between_attempts() {
        let attempts = AtomicUsize::new(0);
        let started = Instant::now();

        let result = (|| async {
            attempts.fetch_add(1, Ordering::SeqCst);
            Err::<(), anyhow::Error>(anyhow::anyhow!("retryable"))
        })
        .retry(
            ConstantBuilder::default()
                .with_delay(DELAY)
                .with_max_times(MAX_TIMES),
        )
        .sleep(EmbassySleeper)
        .await;

        assert!(result.is_err());
        assert_eq!(attempts.load(Ordering::SeqCst), MAX_TIMES + 1);
        assert!(
            started.elapsed() >= DELAY * MAX_TIMES as u32,
            "EmbassySleeper returned before the retry delays elapsed"
        );
    }

    #[test]
    fn test_blocking_retry_sleeps_between_attempts() {
        let attempts = AtomicUsize::new(0);
        let started = Instant::now();

        let result = (|| {
            attempts.fetch_add(1, Ordering::SeqCst);
            Err::<(), anyhow::Error>(anyhow::anyhow!("retryable"))
        })
        .retry(
            ConstantBuilder::default()
                .with_delay(DELAY)
                .with_max_times(MAX_TIMES),
        )
        .sleep(EmbassySleeper)
        .call();

        assert!(result.is_err());
        assert_eq!(attempts.load(Ordering::SeqCst), MAX_TIMES + 1);
        assert!(
            started.elapsed() >= DELAY * MAX_TIMES as u32,
            "EmbassySleeper returned before the retry delays elapsed"
        );
    }

    // Embassy counts time in ticks, so a delay shorter than a millisecond is
    // still a delay. The `std` driver used here reads the clock in whole
    // microseconds, so each wait may end up to one microsecond early.
    const SUB_MILLI_DELAY: Duration = Duration::from_micros(900);
    const TICK: Duration = Duration::from_micros(1);

    #[tokio::test]
    async fn test_async_sleep_waits_below_a_millisecond() {
        let started = Instant::now();

        for _ in 0..MAX_TIMES {
            Sleeper::sleep(&EmbassySleeper, SUB_MILLI_DELAY).await;
        }

        assert!(
            started.elapsed() >= (SUB_MILLI_DELAY - TICK) * MAX_TIMES as u32,
            "EmbassySleeper returned before a sub-millisecond delay elapsed"
        );
    }

    #[test]
    fn test_blocking_sleep_waits_below_a_millisecond() {
        let started = Instant::now();

        for _ in 0..MAX_TIMES {
            BlockingSleeper::sleep(&EmbassySleeper, SUB_MILLI_DELAY);
        }

        assert!(
            started.elapsed() >= (SUB_MILLI_DELAY - TICK) * MAX_TIMES as u32,
            "EmbassySleeper returned before a sub-millisecond delay elapsed"
        );
    }

    // At `tick-hz-16_777_216` this is 1_180_591_620_717_412 ticks, which fits in
    // `u64`, but microseconds times the tick ratio does not.
    const LONG_DELAY: Duration = Duration::from_micros(1 << 46);

    #[test]
    fn test_async_sleep_keeps_long_delays() {
        assert_eq!(embassy_time::TICK_HZ, 16_777_216);
        let mut sleep = pin!(Sleeper::sleep(&EmbassySleeper, LONG_DELAY));
        let mut cx = Context::from_waker(Waker::noop());

        // An embassy `Timer` always yields once before it checks its deadline.
        assert!(sleep.as_mut().poll(&mut cx).is_pending());
        assert!(
            sleep.as_mut().poll(&mut cx).is_pending(),
            "EmbassySleeper finished a long delay at once"
        );
    }

    #[test]
    fn test_blocking_sleep_keeps_long_delays() {
        assert_eq!(embassy_time::TICK_HZ, 16_777_216);
        // `block_for` would wait out the delay, so check the ticks it is given.
        assert_eq!(
            super::to_embassy_duration(LONG_DELAY).as_ticks(),
            1_180_591_620_717_412
        );
    }
}
