pub const COLORS: [&str; 7] = [
    "#E9E5E5", "#FEE2E2", "#FECACA", "#FCA5A5", "#F87171", "#DC2626", "#991B1B",
];
pub fn ist(seconds: i64) -> i32 {
    (seconds + 19800).div_euclid(86400) as i32
}
pub fn pct(k: usize, n: usize) -> usize {
    (100 * k + n / 2).checked_div(n).unwrap_or(0)
}
pub fn color(k: usize, n: usize) -> &'static str {
    COLORS[if k == 0 {
        0
    } else if k == n {
        6
    } else {
        ((6 * k + n / 2) / n).clamp(1, 5)
    }]
}
#[derive(Default, Debug)]
pub struct Stats {
    pub current: usize,
    pub best: usize,
    pub perfect: usize,
    pub done: usize,
    pub total: usize,
}
impl Stats {
    pub fn day(&mut self, k: usize, n: usize, goal: usize, base: usize, today: bool) {
        if n == 0 {
            return;
        }
        self.done += k;
        self.total += n;
        self.perfect += usize::from(k == n);
        if k * base >= goal * n {
            self.current += 1;
            self.best = self.best.max(self.current)
        } else if !today {
            self.current = 0
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentages() {
        assert_eq!([pct(0, 0), pct(5, 6), pct(3, 4)], [0, 83, 75])
    }
    #[test]
    fn palette() {
        for (k, c) in COLORS.iter().enumerate() {
            assert_eq!(color(k, 6), *c)
        }
        assert_eq!(color(2, 4), COLORS[3]);
        assert_eq!(color(19, 20), COLORS[5])
    }
    #[test]
    fn midnight() {
        assert_eq!(ist(66599), 0);
        assert_eq!(ist(66600), 1)
    }
    #[test]
    fn streaks() {
        let mut s = Stats::default();
        for k in [5, 6, 5, 4, 6] {
            s.day(k, 6, 5, 6, false)
        }
        s.day(0, 6, 5, 6, true);
        assert_eq!((s.current, s.best, s.perfect), (1, 3, 2))
    }
    #[test]
    fn proportional() {
        let mut s = Stats::default();
        s.day(0, 0, 5, 6, false);
        s.day(5, 7, 5, 6, false);
        s.day(6, 7, 5, 6, false);
        assert_eq!((s.current, s.perfect), (1, 0))
    }
}
