use std::error::Error;

use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use plotters::style::{IntoFont, TextStyle};

use crate::data::Dataset;

const DARK_GREEN: RGBColor = RGBColor(0, 100, 0);
const GRAY50: RGBColor = RGBColor(127, 127, 127);
const GRID: RGBColor = RGBColor(220, 220, 220);

const WIDTH: u32 = 1800;
const HEIGHT: u32 = 1200;

fn legend_style(color: &RGBColor) -> TextStyle<'_> {
    TextStyle::from(("sans-serif", 24).into_font())
        .pos(Pos::new(HPos::Left, VPos::Center))
        .color(color)
}

/// 原始对照 / 咖啡 / 净效应曲线。
pub fn plot_raw(dataset: &Dataset, delta: &[f64], path: &str) -> Result<(), Box<dyn Error>> {
    let root = BitMapBackend::new(path, (WIDTH, HEIGHT)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for v in dataset
        .control
        .iter()
        .chain(dataset.caffeine.iter())
        .chain(delta.iter())
    {
        ymin = ymin.min(*v);
        ymax = ymax.max(*v);
    }
    let pad = ((ymax - ymin) * 0.05).max(1.0);
    ymin -= pad;
    ymax += pad;

    let control_pts: Vec<(f64, f64)> = dataset
        .time
        .iter()
        .cloned()
        .zip(dataset.control.iter().cloned())
        .collect();
    let caffeine_pts: Vec<(f64, f64)> = dataset
        .time
        .iter()
        .cloned()
        .zip(dataset.caffeine.iter().cloned())
        .collect();
    let delta_pts: Vec<(f64, f64)> = dataset
        .time
        .iter()
        .cloned()
        .zip(delta.iter().cloned())
        .collect();

    {
        let mut chart = ChartBuilder::on(&root)
            .caption(
                "Caffeine Effect on Heart Rate",
                ("sans-serif", 40).into_font(),
            )
            .margin(20)
            .x_label_area_size(60)
            .y_label_area_size(90)
            .build_cartesian_2d(0f64..110f64, ymin..ymax)?;

        chart
            .configure_mesh()
            .x_desc("Time (minutes)")
            .y_desc("Heart Rate (bpm)")
            .light_line_style(GRID)
            .draw()?;

        chart.draw_series(LineSeries::new(
            control_pts.iter().cloned(),
            BLUE.stroke_width(2),
        ))?;
        chart.draw_series(PointSeries::of_element(
            control_pts.iter().cloned(),
            6u32,
            &BLUE,
            &|c, s, st| EmptyElement::at(c) + Circle::new((0, 0), s, st.filled()),
        ))?;

        chart.draw_series(LineSeries::new(
            caffeine_pts.iter().cloned(),
            DARK_GREEN.stroke_width(2),
        ))?;
        chart.draw_series(PointSeries::of_element(
            caffeine_pts.iter().cloned(),
            6u32,
            &DARK_GREEN,
            &|c, s, st| EmptyElement::at(c) + Circle::new((0, 0), s, st.filled()),
        ))?;

        // 净效应：虚线 + 点。
        for seg in dashed_segments(&delta_pts, 2.5, 2.0) {
            chart.draw_series(LineSeries::new(seg.iter().cloned(), RED.stroke_width(2)))?;
        }
        chart.draw_series(PointSeries::of_element(
            delta_pts.iter().cloned(),
            6u32,
            &RED,
            &|c, s, st| EmptyElement::at(c) + Circle::new((0, 0), s, st.filled()),
        ))?;
    }

    root.draw(&Text::new("Control", (1460, 45), legend_style(&BLUE)))?;
    root.draw(&Text::new(
        "Caffeine",
        (1460, 80),
        legend_style(&DARK_GREEN),
    ))?;
    root.draw(&Text::new(
        "Delta (Net Effect)",
        (1460, 115),
        legend_style(&RED),
    ))?;

    root.present()?;
    Ok(())
}

/// LOESS 平滑后的净效应曲线。
pub fn plot_smoothed(
    time: &[f64],
    delta: &[f64],
    smoothed: &[f64],
    path: &str,
) -> Result<(), Box<dyn Error>> {
    let root = BitMapBackend::new(path, (WIDTH, HEIGHT)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for v in delta.iter().chain(smoothed.iter()) {
        ymin = ymin.min(*v);
        ymax = ymax.max(*v);
    }
    let pad = ((ymax - ymin) * 0.08).max(1.0);
    ymin -= pad;
    ymax += pad;

    let raw_pts: Vec<(f64, f64)> = time.iter().cloned().zip(delta.iter().cloned()).collect();
    let smooth_pts: Vec<(f64, f64)> = time.iter().cloned().zip(smoothed.iter().cloned()).collect();

    {
        let mut chart = ChartBuilder::on(&root)
            .caption(
                "Smoothed Net Caffeine Effect (LOESS)",
                ("sans-serif", 40).into_font(),
            )
            .margin(20)
            .x_label_area_size(60)
            .y_label_area_size(90)
            .build_cartesian_2d(0f64..110f64, ymin..ymax)?;

        chart
            .configure_mesh()
            .x_desc("Time (minutes)")
            .y_desc("Delta HR (bpm)")
            .light_line_style(GRID)
            .draw()?;

        chart.draw_series(PointSeries::of_element(
            raw_pts.iter().cloned(),
            9u32,
            &GRAY50,
            &|c, s, st| EmptyElement::at(c) + Circle::new((0, 0), s, st.filled()),
        ))?;

        chart.draw_series(LineSeries::new(
            smooth_pts.iter().cloned(),
            RED.stroke_width(3),
        ))?;
    }

    root.present()?;
    Ok(())
}

/// 在数据坐标下把折线切成虚线段。
fn dashed_segments(points: &[(f64, f64)], dash: f64, gap: f64) -> Vec<[(f64, f64); 2]> {
    let mut segs = Vec::new();
    let mut drawing = true;
    let mut remaining = dash;

    for w in points.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        if len <= 1e-12 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;

        let mut pos = 0.0;
        while pos < len - 1e-9 {
            let step = remaining.min(len - pos);
            let xa = x0 + ux * pos;
            let ya = y0 + uy * pos;
            let xb = x0 + ux * (pos + step);
            let yb = y0 + uy * (pos + step);
            if drawing {
                segs.push([(xa, ya), (xb, yb)]);
            }
            pos += step;
            remaining -= step;
            if remaining <= 1e-9 {
                drawing = !drawing;
                remaining = if drawing { dash } else { gap };
            }
        }
    }

    segs
}
