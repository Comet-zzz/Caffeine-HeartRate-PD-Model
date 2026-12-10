use std::io::{self, Write};
use std::process::exit;

use caffeine_heart_rate_pd_model::data::Dataset;
use caffeine_heart_rate_pd_model::{loess, metrics, plot};

fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().ok();
    let mut s = String::new();
    if io::stdin().read_line(&mut s).is_err() {
        eprintln!("读取输入失败。");
        exit(1);
    }
    s.trim().to_string()
}

fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.1}", v)
    }
}

fn load_interactive() -> Dataset {
    println!("\n咖啡因心率效应模型");
    println!("请选择数据导入方式：");
    println!("  1. 使用内置模拟数据（立即体验）");
    println!("  2. 从 CSV 文件读取（推荐，最高效）");
    println!("  3. 手动输入（备用方案）");
    println!("······");

    let choice = prompt("请输入数字 (1/2/3): ");

    match choice.as_str() {
        "1" => {
            println!("\n正在加载模拟数据...");
            Dataset::demo()
        }
        "2" => {
            println!("\n请确保 CSV 文件包含两列数据（无表头）：");
            println!("  第1列：对照日心率（12个值）");
            println!("  第2列：咖啡日心率（12个值）");
            println!("示例格式（保存为 data.csv）：");
            println!("72, 72");
            println!("71, 76");
            println!("73, 80");
            println!("...（共12行）\n");
            let path = prompt("请输入 CSV 文件路径：");
            match Dataset::from_csv_file(&path) {
                Ok(d) => {
                    println!("数据读取成功！共 {} 个观测值。", d.control.len());
                    d
                }
                Err(e) => {
                    eprintln!("错误：{}", e);
                    exit(1);
                }
            }
        }
        "3" => {
            let control_str =
                prompt("\n请按顺序输入对照日的12个心率值（用空格分隔）：\n对照日心率：");
            let caffeine_str =
                prompt("\n请按顺序输入咖啡日的12个心率值（用空格分隔）：\n咖啡日心率：");
            match Dataset::from_manual(&control_str, &caffeine_str) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("错误：{}", e);
                    exit(1);
                }
            }
        }
        _ => {
            println!("无效选择，请重新运行脚本。");
            exit(0);
        }
    }
}

fn load_from_args(args: &[String]) -> Option<Dataset> {
    match args.get(1).map(|s| s.as_str()) {
        Some("demo") => Some(Dataset::demo()),
        Some("csv") => {
            let path = match args.get(2) {
                Some(p) => p,
                None => {
                    eprintln!("用法：caffeine-pd csv <path>");
                    exit(1);
                }
            };
            match Dataset::from_csv_file(path) {
                Ok(d) => {
                    println!("数据读取成功！共 {} 个观测值。", d.control.len());
                    Some(d)
                }
                Err(e) => {
                    eprintln!("错误：{}", e);
                    exit(1);
                }
            }
        }
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let from_args = load_from_args(&args);
    let interactive = from_args.is_none();
    let dataset = match from_args {
        Some(d) => d,
        None => load_interactive(),
    };

    let delta = dataset.delta();

    println!("\n数据预览");
    println!("{}", "-".repeat(54));
    println!(
        "{:<6} {:>12} {:>14} {:>12}",
        "time", "HR_control", "HR_caffeine", "delta_HR"
    );
    for i in 0..dataset.time.len() {
        println!(
            "{:<6} {:>12} {:>14} {:>12}",
            fmt_num(dataset.time[i]),
            fmt_num(dataset.control[i]),
            fmt_num(dataset.caffeine[i]),
            fmt_num(delta[i])
        );
    }
    println!("{}", "-".repeat(54));

    let result = metrics::compute(&dataset.time, &delta);

    let smoother = loess::Loess::default();
    let smoothed = smoother.smooth(&dataset.time, &delta);

    if let Err(e) = plot::plot_raw(&dataset, &delta, "caffeine_curves_raw.png") {
        eprintln!("保存原始曲线图失败：{}", e);
    }
    if let Err(e) = plot::plot_smoothed(
        &dataset.time,
        &delta,
        &smoothed,
        "caffeine_curves_smoothed.png",
    ) {
        eprintln!("保存平滑曲线图失败：{}", e);
    }

    println!("\n定量结果");
    println!("Tmax (达峰时间) = {} 分钟", fmt_num(result.tmax));
    println!("最大净心率增量 = {} bpm", fmt_num(result.emax));
    println!("AUC (曲线下面积, 0-110min) = {:.2} bpm*min", result.auc);

    println!("\n图片已保存至工作目录。");
    println!("分析完成");

    if interactive {
        print!("\n按回车键退出...");
        io::stdout().flush().ok();
        let mut wait = String::new();
        let _ = io::stdin().read_line(&mut wait);
    }
}
