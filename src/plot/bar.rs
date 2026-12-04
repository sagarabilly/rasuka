use anyhow::{bail, Result};
use plotters::chart::SeriesLabelPosition;
use plotters::coord::Shift;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

use super::{
    categories, chart, colors, draw_legend, index_of, style_mesh, tick, Categories, Figure,
};
use crate::table::{number, Table};

/// Without `y`: how many rows fall in each category, stacked by `hue`.
/// With `y`: the mean of `y` per category, hue groups side by side.
pub struct Bar {
    pub title: String,
    x_label: String,
    y_label: String,
    cats: Vec<String>,
    groups: Vec<String>,
    /// values[category][group], NaN where there's nothing to show
    values: Vec<Vec<f64>>,
    stacked: bool,
}

impl Bar {
    pub fn new(table: &Table, x: &str, y: Option<&str>, hue: Option<&str>) -> Result<Self> {
        let xi = table.column(x)?;
        let yi = y.map(|c| table.column(c)).transpose()?;
        let hi = hue.map(|c| table.column(c)).transpose()?;

        let cats = categories(table.rows.iter().filter_map(|r| r.get(xi)));
        if cats.is_empty() {
            bail!("column '{x}' is empty");
        }
        let groups = match hi {
            Some(i) => categories(table.rows.iter().filter_map(|r| r.get(i))),
            None => vec![String::new()],
        };

        let mut sums = vec![vec![0.0; groups.len()]; cats.len()];
        let mut counts = vec![vec![0usize; groups.len()]; cats.len()];

        for row in &table.rows {
            let Some(c) = row.get(xi).and_then(|v| index_of(&cats, v)) else {
                continue;
            };
            let g = match hi {
                Some(i) => match row.get(i).and_then(|v| index_of(&groups, v)) {
                    Some(g) => g,
                    None => continue,
                },
                None => 0,
            };
            match yi {
                Some(i) => {
                    let Some(v) = row.get(i).and_then(number) else {
                        continue;
                    };
                    sums[c][g] += v;
                    counts[c][g] += 1;
                }
                None => counts[c][g] += 1,
            }
        }

        let values = sums
            .iter()
            .zip(&counts)
            .map(|(s, n)| {
                s.iter()
                    .zip(n)
                    .map(|(&s, &n)| match (yi, n) {
                        (_, 0) => f64::NAN,
                        (Some(_), n) => s / n as f64,
                        (None, n) => n as f64,
                    })
                    .collect()
            })
            .collect();

        let (title, y_label) = match (y, hue) {
            (Some(y), _) => (format!("Average {y} by {x}"), format!("mean {y}")),
            (None, Some(h)) => (format!("{x} by {h}"), "count".to_string()),
            (None, None) => (format!("Count of {x}"), "count".to_string()),
        };

        Ok(Bar {
            title,
            x_label: x.to_string(),
            y_label,
            cats,
            groups,
            values,
            stacked: y.is_none(),
        })
    }

    fn label(&self, v: f64) -> String {
        if self.stacked {
            format!("{v}")
        } else if v.abs() >= 100.0 {
            format!("{v:.0}")
        } else {
            format!("{v:.2}")
        }
    }
}

impl Figure for Bar {
    fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static,
    {
        let tops: Vec<f64> = self
            .values
            .iter()
            .map(|row| {
                let ok = row.iter().copied().filter(|v| !v.is_nan());
                if self.stacked {
                    ok.sum()
                } else {
                    ok.fold(0.0, f64::max)
                }
            })
            .collect();
        let y_max = tops.iter().copied().fold(0.0, f64::max) * 1.12;
        let y_min = self
            .values
            .iter()
            .flatten()
            .copied()
            .filter(|v| !v.is_nan())
            .fold(0.0, f64::min);

        let n = self.cats.len();
        let mut chart = chart(root, &self.title)
            .build_cartesian_2d(Categories(self.cats.clone()), y_min..y_max)?;

        style_mesh(&mut chart.configure_mesh())
            .disable_x_mesh()
            .x_labels(n)
            .x_desc(&self.x_label)
            .y_label_formatter(&tick)
            .y_desc(&self.y_label)
            .draw()?;

        let palette = colors(self.groups.len());
        let k = self.groups.len();
        let width = 0.8;
        let value_style = (super::FONT, 14)
            .into_font()
            .color(&super::MUTED)
            .pos(Pos::new(HPos::Center, VPos::Bottom));

        for (g, (name, &color)) in self.groups.iter().zip(&palette).enumerate() {
            let mut rects = Vec::new();
            for (c, row) in self.values.iter().enumerate() {
                let v = row[g];
                if v.is_nan() {
                    continue;
                }
                let center = c as f64;
                let (x0, x1, base) = if self.stacked {
                    let below: f64 = row[..g].iter().filter(|v| !v.is_nan()).sum();
                    (center - width / 2.0, center + width / 2.0, below)
                } else {
                    let w = width / k as f64;
                    let left = center - width / 2.0 + g as f64 * w;
                    (left + 0.01, left + w - 0.01, 0.0)
                };
                rects.push([(x0, base), (x1, base + v)]);
            }

            let series = chart.draw_series(
                rects
                    .iter()
                    .map(|&r| Rectangle::new(r, color.mix(0.9).filled())),
            )?;
            if k > 1 {
                series.label(name).legend(move |(x, y)| {
                    Rectangle::new([(x, y - 6), (x + 14, y + 6)], color.filled())
                });
            }
            // thin white edge so stacked segments and neighbours read as separate
            chart.draw_series(
                rects
                    .iter()
                    .map(|&r| Rectangle::new(r, WHITE.stroke_width(1))),
            )?;

            if !self.stacked && n * k <= 40 {
                chart.draw_series(rects.iter().map(|r| {
                    let top = r[1].1;
                    let mid = (r[0].0 + r[1].0) / 2.0;
                    EmptyElement::at((mid, top))
                        + Text::new(self.label(top), (0, -4), value_style.clone())
                }))?;
            }
        }

        if self.stacked && n <= 40 {
            chart.draw_series(tops.iter().enumerate().map(|(c, &t)| {
                EmptyElement::at((c as f64, t))
                    + Text::new(self.label(t), (0, -4), value_style.clone())
            }))?;
        }

        if k > 1 {
            draw_legend(&mut chart, SeriesLabelPosition::UpperRight)?;
        }
        Ok(())
    }
}
