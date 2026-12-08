#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub tmax: f64,
    pub emax: f64,
    pub auc: f64,
}

/// 计算药效学指标：Tmax（达峰时间）、Emax（最大净增量）、AUC（梯形法）。
pub fn compute(time: &[f64], delta: &[f64]) -> Metrics {
    let n = delta.len().min(time.len());

    // 达峰：与 R 的 which.max 一致，保留第一个最大值。
    let mut peak_index = 0usize;
    for i in 1..n {
        if delta[i] > delta[peak_index] {
            peak_index = i;
        }
    }

    // 梯形积分。
    let mut auc = 0.0;
    for i in 1..n {
        auc += (time[i] - time[i - 1]) * (delta[i] + delta[i - 1]) / 2.0;
    }

    Metrics {
        tmax: time[peak_index],
        emax: delta[peak_index],
        auc,
    }
}
