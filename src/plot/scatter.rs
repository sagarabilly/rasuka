use anyhow::{bail, Result};
use plotters::coord::Shift;
use plotters::prelude::*;

use super::{
    categories, chart, colors, draw_legend, emptiest_corner, index_of, padded, style_mesh, tick,
    Figure,
};
use crate::stats::linear_fit;
use crate::table::{number, Table};

pub struct Scatter {
    pub title: String,
    x_label: String,
    y_label: String,
    /// (group name, points); a single unnamed group when there's no hue
    groups: Vec<(String, Vec<(f64, f64)>)>,
    fit: bool,
}

impl Scatter {
    pub fn new(table: &Table, x: &str, y: &str, hue: Option<&str>, fit: bool) -> Result<Self> {
        let xi = table.column(x)?;
        let yi = table.column(y)?;
        let hi = hue.map(|h| table.column(h)).transpose()?;

        let names = match hi {
            Some(i) => categories(table.rows.iter().filter_map(|r| r.get(i))),
            None => vec![String::new()],
        };
        let mut points = vec![Vec::new(); names.len()];

        for row in &table.rows {
            let (Some(px), Some(py)) = (row.get(xi).and_then(number), row.get(yi).and_then(number))
            else {
                continue;
            };
            let g = match hi {
                Some(i) => match row.get(i).and_then(|v| index_of(&names, v)) {
                    Some(g) => g,
                    None => continue,
                },
                None => 0,
            };
            points[g].push((px, py));
        }
        let groups: Vec<_> = names.into_iter().zip(points).collect();

        if groups.iter().all(|(_, pts)| pts.is_empty()) {
            bail!("no rows with numbers in both '{x}' and '{y}'");
        }

        Ok(Scatter {
            title: format!("{y} vs {x}"),
            x_label: x.to_string(),
            y_label: y.to_string(),
            groups,
            fit,
        })
    }

    fn points(&self) -> impl Iterator<Item = &(f64, f64)> {
        self.groups.iter().flat_map(|(_, pts)| pts)
    }
}

impl Figure for Scatter {
    fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static,
    {
        let xr = padded(self.points().map(|p| p.0));
        let yr = padded(self.points().map(|p| p.1));
        let (x0, x1) = (xr.start, xr.end);
        let corner = emptiest_corner(self.points(), &xr, &yr);

        let mut chart = chart(root, &self.title).build_cartesian_2d(xr, yr)?;
        style_mesh(&mut chart.configure_mesh())
            .x_desc(&self.x_label)
            .x_label_formatter(&tick)
            .y_label_formatter(&tick)
            .y_desc(&self.y_label)
            .draw()?;

        let palette = colors(self.groups.len());
        let with_legend = self.groups.len() > 1;

        for ((name, pts), &color) in self.groups.iter().zip(&palette) {
            let style = ShapeStyle {
                color: color.mix(0.7),
                filled: true,
                stroke_width: 1,
            };
            let series = chart.draw_series(pts.iter().map(|&p| Circle::new(p, 5, style)))?;
            if with_legend {
                series
                    .label(name)
                    .legend(move |(x, y)| Circle::new((x + 8, y), 5, color.filled()));
            }

            if self.fit {
                if let Some((m, b)) = linear_fit(pts) {
                    // only draw over the x range this group actually covers
                    let lo = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
                    let hi = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
                    let (lo, hi) = (lo.max(x0), hi.min(x1));
                    chart.draw_series(LineSeries::new(
                        [(lo, m * lo + b), (hi, m * hi + b)],
                        color.stroke_width(3),
                    ))?;
                }
            }
        }

        if with_legend {
            draw_legend(&mut chart, corner)?;
        }
        Ok(())
    }
}
