<div align="center">

# Caffeine Effect on Heart Rate — Interactive PD Analysis

![Rust](https://img.shields.io/badge/Rust-%3E%3D%201.70-orange)
![plotters](https://img.shields.io/badge/plotters-visualisation-blue)
![design](https://img.shields.io/badge/design-self--controlled%20crossover-lightgrey)

</div>

An interactive Rust CLI that quantifies the pharmacodynamic (PD) effect of caffeine on resting
heart rate using a **self-controlled crossover design**. It turns a small time–effect dataset into
the core PD metrics — **Tmax**, **Emax**, and **AUC** — and renders publication-ready figures.

## Overview

The tool compares heart rate on a **control day** and a **caffeine day** measured in the same
person, so each subject acts as their own control. The net effect (ΔHR) is the difference between
the two curves, and the PD metrics describe its magnitude and time course — the same
"dose → effect → quantification" logic used in clinical PD analysis.

## Study design

| Item | Value |
| --- | --- |
| Design | Self-controlled crossover (control vs. caffeine) |
| Sampling | 12 time points, every 10 min from 0 to 110 min |
| Signal | Resting heart rate (bpm) |
| Net effect | ΔHR = HR<sub>caffeine</sub> − HR<sub>control</sub> |

## Methods

1. **Net effect** — compute ΔHR at each time point as the paired difference between the caffeine
   and control series, removing any subject-specific baseline offset.
2. **Metrics** — Tmax (time of peak effect), Emax (maximum net HR increase), and AUC over
   0–110 min by the trapezoidal rule.
3. **Trend** — a LOESS smoother (local quadratic, tricube kernel, span = 0.75) describes the temporal
   shape of the net effect without imposing a fixed parametric form.

## Built-in demo data

Choosing option `1` runs the analysis on a demo dataset:

| Time (min) | 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Control (bpm) | 72 | 71 | 73 | 72 | 78 | 74 | 75 | 73 | 72 | 74 | 73 | 71 |
| Caffeine (bpm) | 72 | 76 | 80 | 84 | 86 | 87 | 85 | 83 | 80 | 78 | 76 | 74 |
| ΔHR (bpm) | 0 | 5 | 7 | 12 | 8 | 13 | 10 | 10 | 8 | 4 | 3 | 3 |

**Demo result:** Tmax = 50 min · Emax = 13 bpm · AUC = 815 bpm·min.

## Results

### Raw heart-rate profiles

![Raw control, caffeine, and net-effect curves](caffeine_curves_raw.png)

Control and caffeine heart-rate profiles (solid lines) together with the net effect ΔHR (dashed
line). The caffeine curve rises above control within the first 10 minutes and stays elevated
through the session.

### Smoothed net effect

![Smoothed net caffeine effect (LOESS)](caffeine_curves_smoothed.png)

LOESS smoother over the ΔHR points: a clear rise to a plateau around 40–60 min and a gradual decay
afterwards, with no fixed parametric shape assumed.

## Output

Running the tool prints the PD metrics to the console and saves both figures to the working
directory:

| Metric | Meaning | Demo value |
| --- | --- | ---: |
| Tmax | time to peak net effect | 50 min |
| Emax | maximum net HR increase | 13 bpm |
| AUC | net effect over 0–110 min (trapezoidal) | 815 bpm·min |

- `caffeine_curves_raw.png` — raw control / caffeine / net-effect curves
- `caffeine_curves_smoothed.png` — smoothed net-effect curve

## How to run

1. Install the Rust toolchain (via [rustup](https://rustup.rs/)). Cargo `>= 1.70` is recommended.
2. Build and run the interactive CLI:

   ```bash
   cargo run --release
   ```

   Or use the non-interactive shortcuts:

   ```bash
   cargo run --release -- demo          # built-in demo data
   cargo run --release -- csv data.csv  # read a CSV file
   ```

3. In interactive mode, choose how to provide data:
   - `1` — use the built-in demo data (no file needed)
   - `2` — read from a CSV file (prompts for a path)
   - `3` — type 12 numbers by hand
4. The tool prints the metrics and saves the figures to the working directory.

## CSV input format (option 2)

A plain text file with **no header** and **two columns** (comma- or whitespace-separated):

```csv
72, 72
71, 76
73, 80
72, 84
78, 86
74, 87
75, 85
73, 83
72, 80
74, 78
73, 76
71, 74
```

- Column 1: heart rate on the **control day** (no caffeine)
- Column 2: heart rate on the **caffeine day**
- Exactly 12 rows (one every 10 minutes, from 0 to 110 min)

## Repository structure

| File | Description |
| --- | --- |
| `Cargo.toml` | Rust project manifest; the only dependency is `plotters`. |
| `src/main.rs` | CLI menu, pipeline orchestration, console output. |
| `src/data.rs` | Data input (demo / CSV / manual), validation, and ΔHR. |
| `src/metrics.rs` | Tmax, Emax, and trapezoidal AUC. |
| `src/loess.rs` | LOESS smoother (local quadratic, tricube, span 0.75). |
| `src/plot.rs` | Figure rendering via `plotters`. |
| `caffeine_curves_raw.png` | Raw control / caffeine / net-effect curves. |
| `caffeine_curves_smoothed.png` | LOESS-smoothed net-effect curve. |

## Requirements

- Rust toolchain (`cargo`, `rustc`) — see [rustup.rs](https://rustup.rs/)
- No system libraries required; `plotters` renders PNGs in pure Rust.

## Notes

- This is a personal exploratory tool, not a clinical diagnostic; all results are based on the
  user's own input data.
- The interactive console prompts are written in Chinese.
- With only 12 observations per condition, the metrics (especially AUC and Tmax) are sensitive to
  measurement noise; the LOESS curve is a descriptive summary, not an inferential model.
