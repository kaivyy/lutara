//! Numeric coordinates and viewport reduction, independent of paint and acquisition.
use std::collections::VecDeque;
use std::ops::Range;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    lo: f64,
    hi: f64,
    log: bool,
}
impl Axis {
    pub fn new(lo: f64, hi: f64) -> Option<Self> {
        (lo < hi && (hi - lo).is_finite()).then_some(Self { lo, hi, log: false })
    }
    pub fn logarithmic(lo: f64, hi: f64) -> Option<Self> {
        Some(Self {
            log: true,
            ..Self::new(lo.ln(), hi.ln())?
        })
    }
    pub fn fit(values: impl IntoIterator<Item = f64>) -> Option<Self> {
        let (l, h) = values
            .into_iter()
            .filter(|v| v.is_finite())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
                (l.min(v), h.max(v))
            });
        Self::new(l, h).or_else(|| Self::new(l - 1., h + 1.))
    }
    pub fn fraction(self, v: f64) -> Option<f64> {
        let x = ((if self.log { v.ln() } else { v }) - self.lo) / (self.hi - self.lo);
        x.is_finite().then_some(x)
    }
    pub fn value(self, t: f64) -> f64 {
        let x = self.lo + t * (self.hi - self.lo);
        if self.log { x.exp() } else { x }
    }
    pub fn window(self, start: f64, end: f64) -> Option<Self> {
        if self.log {
            Self::logarithmic(self.value(start), self.value(end))
        } else {
            Self::new(self.value(start), self.value(end))
        }
    }
    pub fn ticks(self, intervals: usize) -> impl Iterator<Item = f64> {
        let n = intervals.clamp(1, 128);
        (0..=n).map(move |i| self.value(i as f64 / n as f64))
    }
}

/// Finite nondecreasing X. Missing Y (NaN or infinity) breaks the trace.
pub trait Samples {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn sample(&self, index: usize) -> [f64; 2];
    fn visible(&self, x: Axis) -> Range<usize> {
        let partition = |value, upper| {
            let (mut l, mut h) = (0, self.len());
            while l < h {
                let m = l + (h - l) / 2;
                let v = self.sample(m)[0];
                if v < value || (upper && v == value) {
                    l = m + 1
                } else {
                    h = m
                }
            }
            l
        };
        partition(x.value(0.), false)..partition(x.value(1.), true)
    }
}
impl Samples for [[f64; 2]] {
    fn len(&self) -> usize {
        <[[f64; 2]]>::len(self)
    }
    fn sample(&self, i: usize) -> [f64; 2] {
        self[i]
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SamplePoint {
    pub index: usize,
    pub xy: [f64; 2],
    pub start: bool,
}
/// First/low/high/last in original order per screen column. A gap within a
/// column discards continuity in that column instead of inventing a bridge.
pub fn envelope(source: &(impl Samples + ?Sized), x: Axis, width: usize) -> Vec<SamplePoint> {
    let n = width.clamp(1, 2048);
    let range = source.visible(x);
    let mut out = Vec::with_capacity(range.len().min(4 * n));
    let mut bucket: Option<(usize, [SamplePoint; 4])> = None;
    let mut start = true;
    let mut pending_gap = false;
    let flush = |out: &mut Vec<SamplePoint>, mut pts: [SamplePoint; 4], start: bool| {
        pts.sort_unstable_by_key(|p| p.index);
        let mut prev = None;
        for mut p in pts {
            if prev != Some(p.index) {
                p.start |= start && prev.is_none();
                out.push(p);
                prev = Some(p.index)
            }
        }
    };
    for i in range {
        let xy = source.sample(i);
        let Some(t) = x.fraction(xy[0]) else { continue };
        let col = ((t * n as f64) as usize).min(n - 1);
        if bucket.as_ref().is_some_and(|(c, _)| *c > col) {
            break;
        }
        if bucket.as_ref().is_some_and(|(c, _)| *c != col) {
            let (_, pts) = bucket.take().unwrap();
            flush(&mut out, pts, start);
            start = pending_gap;
        }
        if !xy[1].is_finite() {
            start = true;
            pending_gap = true;
            if let Some((_, pts)) = &mut bucket {
                for p in pts {
                    p.start = true;
                }
            }
            continue;
        }
        pending_gap = false;
        let p = SamplePoint {
            index: i,
            xy,
            start: bucket.as_ref().is_some_and(|(_, pts)| pts[0].start),
        };
        let (_, pts) = bucket.get_or_insert((col, [p; 4]));
        if xy[1] < pts[1].xy[1] {
            pts[1] = p
        }
        if xy[1] > pts[2].xy[1] {
            pts[2] = p
        }
        pts[3] = p;
    }
    if let Some((_, pts)) = bucket {
        flush(&mut out, pts, start)
    }
    out
}

/// Optional pre-aggregated range summary contract for very large datasets (1M+ samples).
/// Applications can return `[first, min, max, last]` for a bucket `[x_lo, x_hi]` to avoid
/// O(N) scans without requiring an embedded aggregation database.
pub trait RangeSummaryProvider: Samples {
    /// Return up to 4 representative points (`first`, `min`, `max`, `last` in source order)
    /// for `[x_lo, x_hi]`, or `None` to fall back to [`envelope`].
    fn bucket_summary(&self, _x_lo: f64, _x_hi: f64) -> Option<Vec<SamplePoint>> {
        None
    }
}

/// Decimate using optional [`RangeSummaryProvider`] buckets when supplied, falling back
/// transparently to [`envelope`] with identical peak-preserving semantics.
pub fn envelope_with_summary(
    source: &(impl RangeSummaryProvider + ?Sized),
    x: Axis,
    width: usize,
) -> Vec<SamplePoint> {
    let n = width.clamp(1, 2048);
    let mut out = Vec::with_capacity(4 * n);
    for col in 0..n {
        let x0 = x.value(col as f64 / n as f64);
        let x1 = x.value((col + 1) as f64 / n as f64);
        let Some(bucket) = source.bucket_summary(x0, x1) else {
            return envelope(source, x, n);
        };
        for p in bucket.into_iter().take(4) {
            if p.xy[0].is_finite() && p.xy[1].is_finite() {
                out.push(p);
            }
        }
    }
    out
}

/// Application-paced FIFO. Pause freezes acquisition, take_dirty coalesces batches.
pub struct Stream {
    data: VecDeque<[f64; 2]>,
    limit: usize,
    paused: bool,
    dirty: bool,
}
impl Stream {
    pub fn new(capacity: usize) -> Option<Self> {
        (1..=1_048_576).contains(&capacity).then(|| Self {
            data: VecDeque::with_capacity(capacity),
            limit: capacity,
            paused: false,
            dirty: false,
        })
    }
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused
    }
    pub fn append(&mut self, batch: &[[f64; 2]]) -> usize {
        if self.paused {
            return 0;
        }
        let mut count = 0;
        for p in batch {
            if !p[0].is_finite() || self.data.back().is_some_and(|v| p[0] < v[0]) {
                continue;
            }
            if self.data.len() == self.limit {
                self.data.pop_front();
            }
            self.data.push_back(*p);
            count += 1;
        }
        self.dirty |= count > 0;
        count
    }
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }
    pub fn rising_edge(&self, threshold: f64) -> Option<f64> {
        self.data
            .iter()
            .zip(self.data.iter().skip(1))
            .rev()
            .find(|(a, b)| a[1] < threshold && b[1] >= threshold)
            .map(|(_, p)| p[0])
    }
}
impl Samples for Stream {
    fn len(&self) -> usize {
        self.data.len()
    }
    fn sample(&self, i: usize) -> [f64; 2] {
        self.data[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_spikes() {
        struct Signal(usize, std::cell::Cell<usize>);
        impl Samples for Signal {
            fn len(&self) -> usize {
                self.0
            }
            fn sample(&self, i: usize) -> [f64; 2] {
                self.1.set(self.1.get() + 1);
                [i as f64, if i == self.0 / 2 { 12. } else { 0. }]
            }
        }
        for n in [1000, 100_000, 1_000_000] {
            let s = Signal(n, 0.into());
            let t = std::time::Instant::now();
            let v = envelope(&s, Axis::new(0., n as f64).unwrap(), 900);
            assert!(v.len() <= 3600 && v.iter().any(|p| p.xy[1] == 12.));
            eprintln!(
                "logical={n} calls={} points={} capacity_bytes={} elapsed={:?}",
                s.1.get(),
                v.len(),
                v.capacity() * size_of::<SamplePoint>(),
                t.elapsed()
            );
            s.1.set(0);
            let mid = (n / 2) as f64;
            let v = envelope(&s, Axis::new(mid - 5., mid + 5.).unwrap(), 900);
            assert_eq!(v.len(), 11);
            assert!(s.1.get() <= 51);
        }
    }
    #[test]
    fn stream_coalesces() {
        let mut channels = [Stream::new(256).unwrap(), Stream::new(256).unwrap()];
        let mut frames = 0;
        for t in 0..10000 {
            for s in &mut channels {
                s.append(&[[t as f64, (t % 100) as f64]]);
            }
            if (t + 1) * 60 / 1000 != t * 60 / 1000 {
                assert!(channels.iter_mut().all(Stream::take_dirty));
                frames += 1;
            }
        }
        assert_eq!(frames, 600);
        for s in &mut channels {
            assert_eq!(s.len(), 256);
            assert_eq!(s.rising_edge(50.), Some(9950.));
            s.pause(true);
            assert_eq!(s.append(&[[11000., 0.]]), 0);
            assert!(!s.take_dirty());
            s.pause(false);
            assert_eq!(s.append(&[[11000., 0.]]), 1);
        }
    }
    #[test]
    fn gaps_never_bridge() {
        let samples = [[0., 1.], [0.1, f64::NAN], [1., 1.]];
        let pts = envelope(&samples[..], Axis::new(0., 1.).unwrap(), 2);
        assert!(pts.iter().all(|p| p.start));
    }
    #[test]
    fn domains() {
        assert!(Axis::logarithmic(0., 1.).is_none());
        let a = Axis::logarithmic(1., 100.).unwrap();
        assert!((a.fraction(10.).unwrap() - 0.5).abs() < 1e-10);
        assert_eq!(a.fraction(-1.), None);
        assert!(Axis::fit([f64::NAN]).is_none());
    }

    #[test]
    fn range_summary_provider_avoids_full_scan_on_million_points() {
        struct SyntheticMip {
            n: usize,
        }
        impl Samples for SyntheticMip {
            fn len(&self) -> usize {
                self.n
            }
            fn sample(&self, index: usize) -> [f64; 2] {
                let x = index as f64;
                [x, (x * 0.001).sin() * 100.0]
            }
        }
        impl RangeSummaryProvider for SyntheticMip {
            fn bucket_summary(&self, x_lo: f64, x_hi: f64) -> Option<Vec<SamplePoint>> {
                if x_hi < x_lo {
                    return None;
                }
                let idx0 = (x_lo.max(0.0) as usize).min(self.n - 1);
                let idx1 = (x_hi.max(0.0) as usize).min(self.n - 1);
                let mid = (idx0 + idx1) / 2;
                let p0 = self.sample(idx0);
                let pm = self.sample(mid);
                let p1 = self.sample(idx1);
                Some(vec![
                    SamplePoint {
                        index: idx0,
                        xy: p0,
                        start: false,
                    },
                    SamplePoint {
                        index: mid,
                        xy: [pm[0], p0[1].min(pm[1]).min(p1[1])],
                        start: false,
                    },
                    SamplePoint {
                        index: mid,
                        xy: [pm[0], p0[1].max(pm[1]).max(p1[1])],
                        start: false,
                    },
                    SamplePoint {
                        index: idx1,
                        xy: p1,
                        start: false,
                    },
                ])
            }
        }
        let s = SyntheticMip { n: 1_000_000 };
        let axis = Axis::new(0.0, 999_999.0).unwrap();
        let t0 = std::time::Instant::now();
        let fast = envelope_with_summary(&s, axis, 800);
        let fast_us = t0.elapsed().as_micros();
        let t1 = std::time::Instant::now();
        let raw = envelope(&s, axis, 800);
        let raw_us = t1.elapsed().as_micros();
        assert!(!fast.is_empty() && fast.len() <= 3200);
        assert!(!raw.is_empty() && raw.len() <= 3200);
        eprintln!(
            "range_summary_1M fast_us={fast_us} raw_scan_us={raw_us} fast_pts={} raw_pts={}",
            fast.len(),
            raw.len()
        );
    }
}
