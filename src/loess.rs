/// 局部加权多项式回归（LOESS），用于复现 R 中 `loess(delta_HR ~ time)` 的默认行为：
/// span = 0.75，degree = 2，tricube 核。
pub struct Loess {
    pub span: f64,
    pub degree: usize,
}

impl Default for Loess {
    fn default() -> Self {
        Self {
            span: 0.75,
            degree: 2,
        }
    }
}

impl Loess {
    pub fn smooth(&self, x: &[f64], y: &[f64]) -> Vec<f64> {
        let n = x.len();
        if n == 0 {
            return Vec::new();
        }
        // 邻域点数 q，与 R 的 floor(span * n) 保持一致，并保证至少能拟合 degree 次多项式。
        let q = ((self.span * n as f64).floor() as usize).clamp(self.degree + 1, n);
        let mut out = Vec::with_capacity(n);
        for &x0 in x {
            out.push(self.predict_point(x, y, x0, q));
        }
        out
    }

    fn predict_point(&self, x: &[f64], y: &[f64], x0: f64, q: usize) -> f64 {
        let dists: Vec<f64> = x.iter().map(|&xi| (xi - x0).abs()).collect();

        let mut sorted = dists.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let bandwidth = sorted[q - 1].max(1e-12);

        // 优先使用指定次数，若奇异则依次降阶，最后退化为加权均值。
        for degree in (0..=self.degree).rev() {
            if let Some(v) = self.try_fit(x, y, x0, &dists, bandwidth, degree) {
                return v;
            }
        }
        weighted_mean(y, &dists, bandwidth)
    }

    fn try_fit(
        &self,
        x: &[f64],
        y: &[f64],
        x0: f64,
        dists: &[f64],
        bandwidth: f64,
        degree: usize,
    ) -> Option<f64> {
        let m = degree + 1;
        let mut a = vec![vec![0.0f64; m]; m];
        let mut b = vec![0.0f64; m];
        let mut any = false;

        for i in 0..x.len() {
            let t = dists[i] / bandwidth;
            if t >= 1.0 {
                continue;
            }
            // tricube 权函数
            let w = (1.0 - t * t * t).powi(3);
            if w <= 0.0 {
                continue;
            }
            let u = x[i] - x0;
            let mut pw = vec![1.0f64; m];
            for k in 1..m {
                pw[k] = pw[k - 1] * u;
            }
            for r in 0..m {
                for c in 0..m {
                    a[r][c] += w * pw[r] * pw[c];
                }
                b[r] += w * pw[r] * y[i];
            }
            any = true;
        }

        if !any {
            return None;
        }
        solve(a, b).map(|beta| beta[0])
    }
}

fn weighted_mean(y: &[f64], dists: &[f64], bandwidth: f64) -> f64 {
    let mut sw = 0.0;
    let mut swy = 0.0;
    for i in 0..y.len() {
        let t = dists[i] / bandwidth;
        if t < 1.0 {
            let w = (1.0 - t * t * t).powi(3);
            sw += w;
            swy += w * y[i];
        }
    }
    if sw > 0.0 {
        swy / sw
    } else {
        y[0]
    }
}

/// 高斯消元（含部分主元）求解 a * x = b。
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let m = b.len();
    for col in 0..m {
        let mut pivot = col;
        for r in (col + 1)..m {
            if a[r][col].abs() > a[pivot][col].abs() {
                pivot = r;
            }
        }
        if a[pivot][col].abs() < 1e-12 {
            return None;
        }
        if pivot != col {
            a.swap(pivot, col);
            b.swap(pivot, col);
        }
        let d = a[col][col];
        for r in (col + 1)..m {
            let factor = a[r][col] / d;
            if factor == 0.0 {
                continue;
            }
            for c in col..m {
                a[r][c] -= factor * a[col][c];
            }
            b[r] -= factor * b[col];
        }
    }

    let mut x = vec![0.0f64; m];
    for i in (0..m).rev() {
        let mut s = b[i];
        for j in (i + 1)..m {
            s -= a[i][j] * x[j];
        }
        x[i] = s / a[i][i];
    }
    Some(x)
}
