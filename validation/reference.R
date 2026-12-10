#!/usr/bin/env Rscript
# Development-time reference implementation (the "oracle").
#
# Computes the same PD metrics and LOESS values with base R, so the Rust
# implementation can be checked against a standard tool before release.
# This script is NOT part of the shipped program and users never need R.
#
# Usage (from the repository root):
#   Rscript validation/reference.R
#   Rscript validation/reference.R <demo.csv> <expected.csv>

args <- commandArgs(trailingOnly = TRUE)
demo_path <- if (length(args) >= 1) args[[1]] else "validation/demo.csv"
out_path <- if (length(args) >= 2) args[[2]] else "validation/expected.csv"

dat <- read.csv(demo_path, header = FALSE)
if (ncol(dat) < 2 || nrow(dat) != 12) {
  stop("demo.csv must contain exactly 12 rows and 2 columns (control, caffeine)")
}

control <- as.numeric(dat[[1]])
caffeine <- as.numeric(dat[[2]])
time <- seq(0, by = 10, length.out = length(control))
delta <- caffeine - control

# Tmax: first time point at the maximum net effect (mirrors which.max()).
# Emax: maximum net increase.
# AUC: trapezoidal rule over the full sampling window.
tmax <- time[which.max(delta)]
emax <- max(delta)
auc <- sum(diff(time) * (head(delta, -1) + tail(delta, -1)) / 2)

# surface = "direct" evaluates a genuine local fit at each x, which is what
# the pointwise implementation in src/loess.rs does. The default interpolating
# surface would smooth between knots and is not directly comparable.
fit <- loess(
  delta ~ time,
  span = 0.75,
  degree = 2,
  control = loess.control(surface = "direct")
)
fitted <- as.numeric(predict(fit, newdata = data.frame(time = time)))

lines <- c(
  "kind,index,value",
  sprintf("metric,tmax,%.17g", tmax),
  sprintf("metric,emax,%.17g", emax),
  sprintf("metric,auc,%.17g", auc),
  sprintf("loess,%d,%.17g", seq_along(fitted) - 1L, fitted)
)
writeLines(lines, out_path)

cat(sprintf(
  "Reference metrics: Tmax=%.17g  Emax=%.17g  AUC=%.17g\n",
  tmax, emax, auc
))
cat(sprintf("Wrote %s (%d rows)\n", out_path, length(lines) - 1L))
