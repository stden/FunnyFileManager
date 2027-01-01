//! Box filter with alpha-weighted color so transparent pixels do not bleed.

/// At most 4 × 4 input samples per block, even at the source dimension limits.
#[derive(Clone, Copy, Default)]
pub(super) struct Block {
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
    count: u32,
}

impl Block {
    pub(super) fn add(&mut self, group: &[u8], channels: usize) {
        for sample in group.chunks_exact(channels) {
            let (r, g, b, a) = match *sample {
                [gray] => (gray, gray, gray, 255),
                [gray, a] => (gray, gray, gray, a),
                [r, g, b] => (r, g, b, 255),
                [r, g, b, a] => (r, g, b, a),
                _ => continue,
            };
            let alpha = u32::from(a);
            self.red += u32::from(r) * alpha;
            self.green += u32::from(g) * alpha;
            self.blue += u32::from(b) * alpha;
            self.alpha += alpha;
            self.count += 1;
        }
    }

    pub(super) fn rgba(self) -> [u8; 4] {
        let mean = |sum: u32, divisor: u32| {
            u8::try_from((sum + divisor / 2) / divisor.max(1)).unwrap_or(u8::MAX)
        };
        [
            mean(self.red, self.alpha),
            mean(self.green, self.alpha),
            mean(self.blue, self.alpha),
            mean(self.alpha, self.count),
        ]
    }
}
