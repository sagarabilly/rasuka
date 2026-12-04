use std::collections::HashMap;

use anyhow::{bail, Result};
use plotters::coord::Shift;
use plotters::prelude::*;

use super::{
    categories, chart, colors, draw_legend, emptiest_corner, index_of, padded, style_mesh, tick,
    Figure,
};
use crate::table::{number, Table};

/// One line per hue group. When an x value shows up more than once in a group
/// the y values are averaged, so e.g. `-x year -y sales` gives the yearly mean.
pub struct Line {
    pub title: String,
    x_label: String,
    y_label: String,
    series: Vec<(String, Vec<(f64, f64)>)>,
}

impl Line {
    pub fn new(table: &Table, x: &str, y: &str, hue: Option<&str>) -> Result<Self> {
        let xi = table.column(x)?;
        let yi = table.column(y)?;
        let hi = hue.map(|h| table.column(h)).transpose()?;

        let names = match hi {
            Some(i) => categories(table.rows.iter().filter_map(|r| r.get(i))),
            None => vec![String::new()],
        };

        // per group: x (as bits, f64 isn't hashable) -> (sum of y, count)
        let mut acc: Vec<HashMap<u64, (f64, usize)>> = vec![HashMap::new(); names.len()];
        for row in &table.rows {
            let (Some(px), Some(py)) = (row.get(xi).and_then(number), row.get(yi).and_then(number))
            else {
                continue;
            };
            let g = match hi {
                Some(i) => match row.get(i).and_then(|h| index_of(&names, h)) {
                    Some(g) => g,
                    None => continue,
                },
                None => 0,
            };
            let e = acc[g].entry(px.to_bits()).or_insert((0.0, 0));
            e.0 += py;
            e.1 += 1;
        }

        let averaged = acc.iter().flat_map(|m| m.values()).any(|&(_, n)| n > 1);
        let series: Vec<_> = names
            .into_iter()
            .zip(acc)
            .map(|(name, m)| {
                let mut pts: Vec<(f64, f64)> = m
                    .into_iter()
                    .map(|(k, (sum, n))| (f64::from_bits(k), sum / n as f64))
                    .collect();
                pts.sort_by(|a, b| a.0.total_cmp(&b.0));
                (name, pts)
            })
            .collect();

        if series.iter().all(|(_, p)| p.is_empty()) {
            bail!("no rows with numbers in both '{x}' and '{y}'");
        }

        Ok(Line {
            title: format!("{y} over {x}"),
            x_label: x.to_string(),
            y_label: if averaged {
                format!("mean {y}")
            } else {
                y.to_string()
            },
            series,
        })
    }
}

impl Figure for Line {
    fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static,
    {
        let pts = || self.series.iter().flat_map(|(_, p)| p);
        let xr = padded(pts().map(|p| p.0));
        let yr = padded(pts().map(|p| p.1));
        let corner = emptiest_corner(pts(), &xr, &yr);

        let mut chart = chart(root, &self.title).build_cartesian_2d(xr, yr)?;
        style_mesh(&mut chart.configure_mesh())
            .x_desc(&self.x_label)
            .x_label_formatter(&tick)
            .y_label_formatter(&tick)
            .y_desc(&self.y_label)
            .draw()?;

        let k = self.series.len();
        let palette = colors(k);
        let total_points: usize = self.series.iter().map(|(_, p)| p.len()).sum();
        let markers = total_points <= 300;

        for ((name, p), &color) in self.series.iter().zip(&palette) {
            let series =
                chart.draw_series(LineSeries::new(p.iter().copied(), color.stroke_width(3)))?;
            if k > 1 {
                series.label(name).legend(move |(x, y)| {
                    PathElement::new([(x, y), (x + 18, y)], color.stroke_width(3))
                });
            }
            if markers {
                chart.draw_series(p.iter().map(|&pt| Circle::new(pt, 4, color.filled())))?;
                chart.draw_series(
                    p.iter()
                        .map(|&pt| Circle::new(pt, 4, WHITE.stroke_width(1))),
                )?;
            }
        }

        if k > 1 {
            draw_legend(&mut chart, corner)?;
        }
        Ok(())
    }
}
