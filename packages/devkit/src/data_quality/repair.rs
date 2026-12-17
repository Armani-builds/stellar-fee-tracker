//! Fills small timestamp gaps in a fee-value time series via linear
//! interpolation.
//!
//! Closes #764.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimestampedValue {
    pub unix_time: u64,
    pub value: f64,
}

pub struct RepairPipeline {
    /// Gaps up to this many seconds are interpolated; larger gaps are left
    /// as-is rather than guessed at.
    max_gap_secs: u64,
}

impl RepairPipeline {
    pub fn new(max_gap_secs: u64) -> Self {
        Self { max_gap_secs }
    }

    /// Interpolates a missing point directly between two known points when
    /// their gap is small enough, returning `None` (leaving the series
    /// untouched) otherwise. `series` must be sorted by `unix_time`
    /// ascending.
    pub fn repair(
        &self,
        series: &[TimestampedValue],
        missing_at: u64,
    ) -> Option<TimestampedValue> {
        debug_assert!(
            series.windows(2).all(|w| w[0].unix_time <= w[1].unix_time),
            "RepairPipeline::repair requires `series` sorted by unix_time"
        );
        // Binary search (O(log n)) for the neighbours either side of `missing_at`.
        let lo = series.partition_point(|p| p.unix_time < missing_at);
        let hi = series.partition_point(|p| p.unix_time <= missing_at);
        let before = series.get(lo.checked_sub(1)?)?;
        let after = series.get(hi)?;

        let gap = after.unix_time.saturating_sub(before.unix_time);
        if gap == 0 || gap > self.max_gap_secs {
            return None;
        }

        let fraction = (missing_at - before.unix_time) as f64 / gap as f64;
        let value = before.value + (after.value - before.value) * fraction;
        Some(TimestampedValue { unix_time: missing_at, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tv(unix_time: u64, value: f64) -> TimestampedValue {
        TimestampedValue { unix_time, value }
    }

    #[test]
    fn duplicate_timestamps_use_the_nearest_neighbours() {
        let series = [tv(10, 1.0), tv(10, 2.0), tv(20, 4.0)];
        let repaired = RepairPipeline::new(60).repair(&series, 15).unwrap();
        assert_eq!(repaired, tv(15, 3.0));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "sorted by unix_time")]
    fn unsorted_input_is_rejected_in_debug_builds() {
        let series = [tv(20, 4.0), tv(10, 1.0)];
        RepairPipeline::new(60).repair(&series, 15);
    }
}
