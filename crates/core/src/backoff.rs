use std::time::Duration;

/// Exponential backoff with jitter. `random` spreads clients that lost the
/// same server across the second half of the delay.
pub(crate) fn delay(attempt: u32, base: Duration, max: Duration, random: u64) -> Duration {
    let factor = 1u32
        .checked_shl(attempt.saturating_sub(1))
        .unwrap_or(u32::MAX);
    let full = base.saturating_mul(factor).min(max);
    let half = full / 2;
    let spread = half.as_millis() as u64;
    half + Duration::from_millis(random % (spread + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: Duration = Duration::from_millis(100);
    const MAX: Duration = Duration::from_secs(1);

    #[test]
    fn grows_then_caps() {
        // The largest jitter yields the full delay.
        assert_eq!(delay(1, BASE, MAX, 50), Duration::from_millis(100));
        assert_eq!(delay(2, BASE, MAX, 100), Duration::from_millis(200));
        assert_eq!(delay(10, BASE, MAX, 500), MAX);
        assert_eq!(delay(u32::MAX, BASE, MAX, 500), MAX);
    }

    #[test]
    fn stays_within_half_and_full() {
        for random in [0, 1, 99, u64::MAX] {
            let d = delay(3, BASE, MAX, random);
            assert!(d >= Duration::from_millis(200) && d <= Duration::from_millis(400));
        }
    }
}
