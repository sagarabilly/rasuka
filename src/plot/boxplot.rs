use anyhow::{bail, Result};
use plotters::coord::Shift;
use plotters::prelude::*;

use super::{categories, chart, colors, index_of, padded, style_mesh, tick, Categories, Figure};
use crate::stats::quantile;
use crate::table::{number, Table};

const EDGE: RGBColor = RGBColor(0x44, 0x44, 0x44);

pub struct BoxPlot {
    pub title: String,
    x_label: String,
    y_label: String,
    /// sorted values per group
    groups: Vec<(String, Vec<f64>)>,
}

impl BoxPlot {
    pub fn new(table: &Table, y: &str, x: Option<&str>) -> Result<Self> {
        let yi = table.column(y)?;
        let xi = x.map(|c| table.column(c)).transpose()?;

        let names = match xi {
            Some(i) => categories(table.rows.iter().filter_map(|r| r.get(i))),
            None => vec![y.to_string()],
        };
        let mut values = vec![Vec::new(); names.len()];
        for row in &table.rows {
            let Some(v) = row.get(yi).and_then(number) else {
                continue;
            };
            let g = match xi {
                Some(i) => match row.get(i).and_then(|c| index_of(&names, c)) {
                    Some(g) => g,
                    None => continue,
                },
                None => 0,
            };
            values[g].push(v);
        }

        let groups: Vec<_> = names
            .into_iter()
            .zip(values)
            .filter(|(_, v)| !v.is_empty())
            .map(|(n, mut v)| {
                v.sort_by(f64::total_cmp);
                (n, v)
            })
            .collect();
        if groups.is_empty() {
            bail!("column '{y}' has no numeric values");
        }

        Ok(BoxPlot {
            title: match x {
                Some(x) => format!("{y} by {x}"),
                None => format!("Spread of {y}"),
            },
            x_label: x.unwrap_or_default().to_string(),
            y_label: y.to_string(),
            groups,
        })
    }
}

impl Figure for BoxPlot {
    fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static,
    {
        let n = self.groups.len();
        let names = self.groups.iter().map(|g| g.0.clone()).collect();
        let yr = padded(self.groups.iter().flat_map(|(_, v)| v).copied());

        let mut chart = chart(root, &self.title).build_cartesian_2d(Categories(names), yr)?;
        style_mesh(&mut chart.configure_mesh())
            .disable_x_mesh()
            .x_labels(n)
            .x_desc(&self.x_label)
            .y_label_formatter(&tick)
            .y_desc(&self.y_label)
            .draw()?;

        let palette = colors(n);
        let half = 0.3;
        let edge = EDGE.stroke_width(2);

        for (i, ((_, v), &color)) in self.groups.iter().zip(&palette).enumerate() {
            let c = i as f64;
            let q1 = quantile(v, 0.25);
            let med = quantile(v, 0.5);
            let q3 = quantile(v, 0.75);
            let reach = 1.5 * (q3 - q1);

            // whiskers go to the furthest point still within 1.5 IQR of the box
            let lo = v.iter().copied().find(|&x| x >= q1 - reach).unwrap_or(q1);
            let hi = v
                .iter()
                .rev()
                .copied()
                .find(|&x| x <= q3 + reach)
                .unwrap_or(q3);

            chart.draw_series([
                PathElement::new([(c, q3), (c, hi)], edge),
                PathElement::new([(c, q1), (c, lo)], edge),
                PathElement::new([(c - half / 2.5, hi), (c + half / 2.5, hi)], edge),
                PathElement::new([(c - half / 2.5, lo), (c + half / 2.5, lo)], edge),
            ])?;
            chart.draw_series([
                Rectangle::new([(c - half, q1), (c + half, q3)], color.mix(0.85).filled()),
                Rectangle::new([(c - half, q1), (c + half, q3)], edge),
            ])?;
            chart.draw_series([PathElement::new(
                [(c - half, med), (c + half, med)],
                EDGE.stroke_width(3),
            )])?;

            let outliers = v.iter().filter(|&&x| x < lo || x > hi);
            chart.draw_series(outliers.map(|&x| Circle::new((c, x), 4, EDGE.stroke_width(1))))?;
        }
        Ok(())
    }
}
