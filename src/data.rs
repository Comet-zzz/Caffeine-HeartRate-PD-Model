use std::fs;

pub const N_POINTS: usize = 12;

#[derive(Debug, Clone)]
pub struct Dataset {
    pub time: Vec<f64>,
    pub control: Vec<f64>,
    pub caffeine: Vec<f64>,
}

impl Dataset {
    pub fn new(control: Vec<f64>, caffeine: Vec<f64>) -> Result<Self, String> {
        if control.len() != N_POINTS || caffeine.len() != N_POINTS {
            return Err(format!(
                "数据长度不正确：对照日 {} 个，咖啡日 {} 个，需要 {} 个。",
                control.len(),
                caffeine.len(),
                N_POINTS
            ));
        }
        let time = (0..N_POINTS).map(|i| i as f64 * 10.0).collect();
        Ok(Self {
            time,
            control,
            caffeine,
        })
    }

    pub fn demo() -> Self {
        let control = vec![
            72.0, 71.0, 73.0, 72.0, 78.0, 74.0, 75.0, 73.0, 72.0, 74.0, 73.0, 71.0,
        ];
        let caffeine = vec![
            72.0, 76.0, 80.0, 84.0, 86.0, 87.0, 85.0, 83.0, 80.0, 78.0, 76.0, 74.0,
        ];
        Self::new(control, caffeine).expect("内置模拟数据应当合法")
    }

    pub fn delta(&self) -> Vec<f64> {
        self.caffeine
            .iter()
            .zip(self.control.iter())
            .map(|(c, b)| c - b)
            .collect()
    }

    pub fn from_csv_file(path: &str) -> Result<Self, String> {
        let content = fs::read_to_string(path).map_err(|e| format!("无法读取文件 {}：{}", path, e))?;
        Self::from_csv_str(&content)
    }

    pub fn from_csv_str(content: &str) -> Result<Self, String> {
        let mut control = Vec::new();
        let mut caffeine = Vec::new();
        for (line_no, raw) in content.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            let fields: Vec<&str> = line
                .split(|c: char| c == ',' || c == '\t' || c == ';' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .collect();
            if fields.len() < 2 {
                return Err(format!("第 {} 行格式不正确：{:?}", line_no + 1, raw));
            }
            let c: f64 = fields[0]
                .trim()
                .parse()
                .map_err(|_| format!("第 {} 行第 1 列不是数字：{:?}", line_no + 1, fields[0]))?;
            let k: f64 = fields[1]
                .trim()
                .parse()
                .map_err(|_| format!("第 {} 行第 2 列不是数字：{:?}", line_no + 1, fields[1]))?;
            control.push(c);
            caffeine.push(k);
        }
        Self::new(control, caffeine)
    }

    pub fn from_manual(control_str: &str, caffeine_str: &str) -> Result<Self, String> {
        let control = parse_numbers(control_str)?;
        let caffeine = parse_numbers(caffeine_str)?;
        Self::new(control, caffeine)
    }
}

fn parse_numbers(s: &str) -> Result<Vec<f64>, String> {
    s.split_whitespace()
        .map(|t| t.parse::<f64>().map_err(|_| format!("无法解析数字：{:?}", t)))
        .collect()
}
