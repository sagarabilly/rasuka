use anyhow::{bail, Result};
use plotters::chart::SeriesLabelPosition;
use plotters::coord::Shift;
use plotters::prelude::*;

use super::{categories, chart, colors, draw_legend, index_of, style_mesh, tick, Figure};
use crate::stats::quantile;
use crate::table::{number, Table};

pub struct Hist {
    pub title: String,
    label: String,
    groups: Vec<(String, Vec<f64>)>,
    bins: usize,
}

impl Hist {
    pub fn new(table: &Table, x: &str, hue: Option<&str>, bins: Option<usize>) -> Result<Self> {
        let xi = table.column(x)?;
        let hi = hue.map(|h| table.column(h)).transpose()?;

        let names = match hi {
            Some(i) => categories(table.rows.iter().filter_map(|r| r.get(i))),
            None => vec![String::new()],
        };
        let mut values = vec![Vec::new(); names.len()];
        for row in &table.rows {
            let Some(v) = row.get(xi).and_then(number) else {
                continue;
            };
            let g = match hi {
                Some(i) => match row.get(i).and_then(|h| index_of(&names, h)) {
                    Some(g) => g,
                    None => continue,
                },
                None => 0,
            };
            values[g].push(v);
        }

        let mut all: Vec<f64> = values.iter().flatten().copied().collect();
        if all.is_empty() {
            bail!("column '{x}' has no numeric values");
        }
        all.sort_by(f64::total_cmp);

        Ok(Hist {
            title: format!("Distribution of {x}"),
            label: x.to_string(),
            groups: names.into_iter().zip(values).collect(),
            bins: bins.unwrap_or_else(|| auto_bins(&all)).max(1),
        })
    }
}

/// Freedman–Diaconis bin count, kept within a range that still looks like a histogram.
fn auto_bins(sorted: &[f64]) -> usize {
    let n = sorted.len() as f64;
    let range = sorted[sorted.len() - 1] - sorted[0];
    let iqr = quantile(sorted, 0.75) - quantile(sorted, 0.25);
    if range == 0.0 {
        return 1;
    }
    let bins = if iqr > 0.0 {
        let width = 2.0 * iqr / n.cbrt();
        (range / width).ceil()
    } else {
        n.log2().ceil() + 1.0 // Sturges
    };
    (bins as usize).clamp(5, 60)
}

impl Figure for Hist {
    fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static,
    {
        let all = self.groups.iter().flat_map(|(_, v)| v);
        let lo = all.clone().copied().fold(f64::INFINITY, f64::min);
        let mut hi = all.copied().fold(f64::NEG_INFINITY, f64::max);
        if hi == lo {
            hi = lo + 1.0;
        }
        let width = (hi - lo) / self.bins as f64;

        let counts: Vec<Vec<u32>> = self
            .groups
            .iter()
            .map(|(_, vals)| {
                let mut c = vec![0; self.bins];
                for &v in vals {
                    let b = (((v - lo) / width) as usize).min(self.bins - 1);
                    c[b] += 1;
                }
                c
            })
            .collect();
        let y_max = counts.iter().flatten().copied().max().unwrap_or(1) as f64 * 1.08;

        let mut chart = chart(root, &self.title).build_cartesian_2d(lo..hi, 0.0..y_max)?;
        style_mesh(&mut chart.configure_mesh())
            .disable_x_mesh()
            .x_desc(&self.label)
            .x_label_formatter(&tick)
            .y_label_formatter(&tick)
            .y_desc("count")
            .draw()?;

        let k = self.groups.len();
        // overlapping groups need to stay see-through
        let alpha = if k > 1 { 0.5 } else { 0.85 };
        let palette = colors(k);

        for (((name, _), c), &color) in self.groups.iter().zip(&counts).zip(&palette) {
            let rects: Vec<_> = c
                .iter()
                .enumerate()
                .filter(|(_, &n)| n > 0)
                .map(|(b, &n)| {
                    let x0 = lo + b as f64 * width;
                    [(x0, 0.0), (x0 + width, n as f64)]
                })
                .collect();

            let series = chart.draw_series(
                rects
                    .iter()
                    .map(|&r| Rectangle::new(r, color.mix(alpha).filled())),
            )?;
            if k > 1 {
                series.label(name).legend(move |(x, y)| {
                    Rectangle::new([(x, y - 6), (x + 14, y + 6)], color.mix(alpha).filled())
                });
            }
            chart.draw_series(
                rects
                    .iter()
                    .map(|&r| Rectangle::new(r, WHITE.stroke_width(1))),
            )?;
        }

        if k > 1 {
            draw_legend(&mut chart, SeriesLabelPosition::UpperRight)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::auto_bins;

    #[test]
    fn bins_stay_in_range() {
        let flat = vec![3.0; 50];
        assert_eq!(auto_bins(&flat), 1);

        let spread: Vec<f64> = (0..1000).map(|i| i as f64).collect();
        let b = auto_bins(&spread);
        assert!((5..=60).contains(&b));
    }
}
