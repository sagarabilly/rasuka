pub mod bar;
pub mod boxplot;
pub mod heatmap;
pub mod hist;
pub mod line;
pub mod scatter;

use std::cmp::Ordering;
use std::path::Path;

use anyhow::{bail, Result};
use plotters::chart::{ChartContext, MeshStyle, SeriesLabelPosition};
use plotters::coord::ranged1d::{KeyPointHint, NoDefaultFormatting, Ranged, ValueFormatter};
use plotters::coord::Shift;
use plotters::prelude::*;

pub const FONT: &str = "sans-serif";
pub const TEXT: RGBColor = RGBColor(0x2b, 0x2b, 0x2b);
pub const MUTED: RGBColor = RGBColor(0x6b, 0x6b, 0x6b);
pub const GRID: RGBColor = RGBColor(0xe8, 0xe8, 0xe8);
pub const AXIS: RGBColor = RGBColor(0xb0, 0xb0, 0xb0);

// muted, colorblind-friendlier set that still looks fine on white
const PALETTE: [RGBColor; 10] = [
    RGBColor(0x4c, 0x72, 0xb0),
    RGBColor(0xdd, 0x84, 0x52),
    RGBColor(0x55, 0xa8, 0x68),
    RGBColor(0xc4, 0x4e, 0x52),
    RGBColor(0x81, 0x72, 0xb3),
    RGBColor(0x93, 0x78, 0x60),
    RGBColor(0xda, 0x8b, 0xc3),
    RGBColor(0x8c, 0x8c, 0x8c),
    RGBColor(0xcc, 0xb9, 0x74),
    RGBColor(0x64, 0xb5, 0xcd),
];

/// `n` distinct colors. Past ten groups the fixed palette starts repeating,
/// so spread hues around the color wheel instead.
pub fn colors(n: usize) -> Vec<RGBColor> {
    if n <= PALETTE.len() {
        return PALETTE[..n.max(1)].to_vec();
    }
    (0..n)
        .map(|i| {
            // stop short of a full turn so the first and last group don't look alike
            let (r, g, b) = HSLColor(0.85 * i as f64 / n as f64, 0.5, 0.5).rgb();
            RGBColor(r, g, b)
        })
        .collect()
}

pub trait Figure {
    fn title_mut(&mut self) -> &mut String;

    fn draw<DB>(&self, root: &DrawingArea<DB, Shift>) -> Result<()>
    where
        DB: DrawingBackend,
        DB::ErrorType: 'static;
}

pub fn save(fig: &impl Figure, out: &Path, size: (u32, u32)) -> Result<()> {
    let ext = out
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "svg" => {
            let root = SVGBackend::new(out, size).into_drawing_area();
            root.fill(&WHITE)?;
            fig.draw(&root)?;
            root.present()?;
        }
        "png" => {
            let root = BitMapBackend::new(out, size).into_drawing_area();
            root.fill(&WHITE)?;
            fig.draw(&root)?;
            root.present()?;
        }
        _ => bail!(
            "don't know how to write '{}', use .svg or .png",
            out.display()
        ),
    }
    println!("saved {}", out.display());
    Ok(())
}

/// Chart builder with the title and margins every plot shares.
pub fn chart<'a, 'b, DB: DrawingBackend>(
    root: &'a DrawingArea<DB, Shift>,
    title: &str,
) -> ChartBuilder<'a, 'b, DB> {
    let mut b = ChartBuilder::on(root);
    b.caption(title, (FONT, 28).into_font().color(&TEXT))
        .margin(28)
        .margin_top(20)
        .x_label_area_size(56)
        .y_label_area_size(72);
    b
}

/// Light grid, grey axis lines, readable labels.
pub fn style_mesh<'m, 'a, 'b, X, Y, DB>(
    mesh: &'m mut MeshStyle<'a, 'b, X, Y, DB>,
) -> &'m mut MeshStyle<'a, 'b, X, Y, DB>
where
    X: Ranged,
    Y: Ranged,
    DB: DrawingBackend,
{
    mesh.bold_line_style(GRID)
        .light_line_style(TRANSPARENT)
        .axis_style(AXIS)
        .label_style((FONT, 15).into_font().color(&MUTED))
        .axis_desc_style((FONT, 17).into_font().color(&TEXT))
        .x_labels(10)
        .y_labels(8)
}

pub fn draw_legend<'a, DB, CT>(
    chart: &mut ChartContext<'a, DB, CT>,
    position: SeriesLabelPosition,
) -> Result<()>
where
    DB: DrawingBackend + 'a,
    DB::ErrorType: 'static,
    CT: plotters::coord::CoordTranslate,
{
    chart
        .configure_series_labels()
        .position(position)
        .background_style(WHITE.mix(0.92))
        .border_style(GRID)
        .margin(12)
        .legend_area_size(22)
        .label_font((FONT, 15).into_font().color(&TEXT))
        .draw()?;
    Ok(())
}

/// Pick the plot corner with the fewest data points in it, so the legend
/// doesn't sit on top of the data. Upper corners win ties.
pub fn emptiest_corner<'p>(
    points: impl Iterator<Item = &'p (f64, f64)>,
    x: &std::ops::Range<f64>,
    y: &std::ops::Range<f64>,
) -> SeriesLabelPosition {
    let mut hits = [0usize; 4]; // upper right, upper left, lower right, lower left
    for &(px, py) in points {
        let nx = (px - x.start) / (x.end - x.start);
        let ny = (py - y.start) / (y.end - y.start);
        let right = nx > 0.6;
        let left = nx < 0.4;
        if ny > 0.6 {
            hits[0] += right as usize;
            hits[1] += left as usize;
        } else if ny < 0.4 {
            hits[2] += right as usize;
            hits[3] += left as usize;
        }
    }
    let best = (0..4).min_by_key(|&i| hits[i]).unwrap();
    [
        SeriesLabelPosition::UpperRight,
        SeriesLabelPosition::UpperLeft,
        SeriesLabelPosition::LowerRight,
        SeriesLabelPosition::LowerLeft,
    ][best]
        .clone()
}

/// Axis for categorical data: category `i` sits at x = i and the ticks are
/// labelled with the category names.
pub struct Categories(pub Vec<String>);

impl Ranged for Categories {
    type FormatOption = NoDefaultFormatting;
    type ValueType = f64;

    fn map(&self, v: &f64, limit: (i32, i32)) -> i32 {
        let t = (v + 0.5) / self.0.len() as f64;
        limit.0 + ((limit.1 - limit.0) as f64 * t).round() as i32
    }

    fn key_points<H: KeyPointHint>(&self, hint: H) -> Vec<f64> {
        // if there are too many categories, label every few instead of overlapping them
        let n = self.0.len();
        let step = n.div_ceil(hint.max_num_points().max(1)).max(1);
        (0..n).step_by(step).map(|i| i as f64).collect()
    }

    fn range(&self) -> std::ops::Range<f64> {
        -0.5..self.0.len() as f64 - 0.5
    }
}

impl ValueFormatter<f64> for Categories {
    fn format_ext(&self, v: &f64) -> String {
        let i = v.round();
        if i < 0.0 {
            return String::new();
        }
        self.0.get(i as usize).cloned().unwrap_or_default()
    }
}

/// Tick label without the noise: "1950" instead of "1950.0", "0.3" instead of "0.300".
pub fn tick(v: &f64) -> String {
    if v.abs() < 1e-9 {
        return "0".to_string();
    }
    if (v - v.round()).abs() < 1e-9 {
        return format!("{v:.0}");
    }
    let s = format!("{v:.3}");
    s.trim_end_matches('0').to_string()
}

/// Data range with a little breathing room on both ends.
pub fn padded(values: impl Iterator<Item = f64>) -> std::ops::Range<f64> {
    let (lo, hi) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    });
    let pad = if hi > lo { (hi - lo) * 0.05 } else { 1.0 };
    (lo - pad)..(hi + pad)
}

/// Unique values in a sensible order: numbers ascending, text in the order it
/// first shows up in the file (keeps things like month names in order).
pub fn categories<'a>(values: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for v in values {
        if !v.is_empty() && !seen.iter().any(|s| s == v) {
            seen.push(v.to_string());
        }
    }
    if seen.iter().all(|s| s.parse::<f64>().is_ok()) {
        seen.sort_by(|a, b| {
            let (a, b) = (a.parse::<f64>().unwrap(), b.parse::<f64>().unwrap());
            a.partial_cmp(&b).unwrap_or(Ordering::Equal)
        });
    }
    seen
}

pub fn index_of(list: &[String], value: &str) -> Option<usize> {
    list.iter().position(|v| v == value)
}
