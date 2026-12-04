use anyhow::{bail, Result};
use plotters::coord::Shift;
use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

use super::{Categories, FONT, GRID, MUTED, TEXT};
use crate::stats::pearson;
use crate::table::{number, Table};

/// Pearson correlation between every pair of numeric columns.
pub struct Corr {
    pub title: String,
    names: Vec<String>,
    matrix: Vec<Vec<f64>>,
}

impl Corr {
    pub fn new(table: &Table, columns: &[String]) -> Result<Self> {
        let idx: Vec<usize> = if columns.is_empty() {
            table.numeric_columns()
        } else {
            columns
                .iter()
                .map(|c| table.column(c))
                .collect::<Result<_>>()?
        };
        if idx.len() < 2 {
            bail!("need at least two numeric columns for a correlation matrix");
        }

        let matrix = idx
            .iter()
            .map(|&a| {
                idx.iter()
                    .map(|&b| {
                        // only rows where both cells are filled in
                        let pairs: Vec<(f64, f64)> = table
                            .rows
                            .iter()
                            .filter_map(|r| Some((number(r.get(a)?)?, number(r.get(b)?)?)))
                            .collect();
                        pearson(&pairs)
                    })
                    .collect()
            })
            .collect();

        Ok(Corr {
            title: "Correlation (Pearson)".to_string(),
            names: idx.iter().map(|&i| table.name(i).to_string()).collect(),
            matrix,
        })
    }
}

/// Blue for -1, light grey for 0, red for +1.
fn diverging(r: f64) -> RGBColor {
    const NEG: (f64, f64, f64) = (59.0, 76.0, 192.0);
    const MID: (f64, f64, f64) = (236.0, 236.0, 236.0);
    const POS: (f64, f64, f64) = (180.0, 4.0, 38.0);

    let t = r.clamp(-1.0, 1.0).abs();
    let end = if r < 0.0 { NEG } else { POS };
    let mix = |a: f64, b: f64| (a + (b - a) * t).round() as u8;
    RGBColor(mix(MID.0, end.0), mix(MID.1, end.1), mix(MID.2, end.2))
}

impl super::Figure for Corr {
    fn title_mut(&mut self) -> &mut String {
        &mut self.title
    }

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static,
    {
        let root = root.titled(&self.title, (FONT, 28).into_font().color(&TEXT))?;
        let (w, h) = root.dim_in_pixel();

        let n = self.names.len();
        let longest = self
            .names
            .iter()
            .map(|s| s.chars().count())
            .max()
            .unwrap_or(0) as u32;
        let label_area = (longest * 9 + 16).min(w / 3);

        // keep the cells square and park the color bar to the right
        let grid = (h - 40).min(w - label_area - 160);
        let block = grid + label_area + 20 + 110;
        let (_, root) = root.split_horizontally(w.saturating_sub(block) / 2);
        let (main, rest) = root.split_horizontally(grid + label_area + 20);
        let (bar, _) = rest.split_horizontally(110);

        // row 0 goes at the top, so the y axis gets the names in reverse
        let flipped = self.names.iter().rev().cloned().collect();
        let mut chart = ChartBuilder::on(&main)
            .margin(10)
            .x_label_area_size(40)
            .y_label_area_size(label_area)
            .build_cartesian_2d(Categories(self.names.clone()), Categories(flipped))?;

        chart
            .configure_mesh()
            .disable_mesh()
            .axis_style(TRANSPARENT)
            .x_labels(n)
            .y_labels(n)
            .label_style((FONT, 15).into_font().color(&TEXT))
            .draw()?;

        let font_size = (34.0 - 2.5 * n as f64).clamp(11.0, 24.0);
        for (row, values) in self.matrix.iter().enumerate() {
            let y = (n - 1 - row) as f64;
            for (col, &r) in values.iter().enumerate() {
                let x = col as f64;
                let cell = [(x - 0.5, y - 0.5), (x + 0.5, y + 0.5)];
                let fill = if r.is_nan() { GRID } else { diverging(r) };

                chart.draw_series([
                    Rectangle::new(cell, fill.filled()),
                    Rectangle::new(cell, WHITE.stroke_width(2)),
                ])?;

                let text = if r.is_nan() {
                    "–".to_string()
                } else {
                    format!("{r:.2}")
                };
                let color = if r.abs() > 0.55 { WHITE } else { TEXT };
                let style = (FONT, font_size)
                    .into_font()
                    .color(&color)
                    .pos(Pos::new(HPos::Center, VPos::Center));
                chart.draw_series([Text::new(text, (x, y), style)])?;
            }
        }

        // color bar, lined up with the grid
        let mut scale = ChartBuilder::on(&bar)
            .margin_top(10)
            .margin_bottom(50)
            .margin_left(24)
            .y_label_area_size(46)
            .build_cartesian_2d(0.0..1.0, -1.0..1.0)?;
        scale
            .configure_mesh()
            .disable_mesh()
            .disable_x_axis()
            .axis_style(TRANSPARENT)
            .y_labels(5)
            .y_label_formatter(&|v| format!("{v:.1}"))
            .label_style((FONT, 14).into_font().color(&MUTED))
            .draw()?;

        let steps = 100;
        scale.draw_series((0..steps).map(|i| {
            let a = -1.0 + 2.0 * i as f64 / steps as f64;
            let b = a + 2.0 / steps as f64;
            Rectangle::new([(0.0, a), (1.0, b)], diverging((a + b) / 2.0).filled())
        }))?;
        Ok(())
    }
}
