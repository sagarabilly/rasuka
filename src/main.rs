mod describe;
mod plot;
mod stats;
mod table;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};

use crate::plot::{bar::Bar, boxplot::BoxPlot, heatmap::Corr, hist::Hist, line::Line};
use crate::plot::{scatter::Scatter, Figure};
use crate::table::Table;

/// RASUKA (Rust Kaiseki) - quick look at a CSV file from the terminal.
///
/// Plots are saved as SVG by default, give -o a .png name to get a PNG instead.
#[derive(Parser)]
#[command(name = "rasuka", version, author = "sagarabilly")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scatter plot of two numeric columns
    Scatter {
        /// CSV file to read
        file: PathBuf,
        #[arg(short)]
        x: String,
        #[arg(short)]
        y: String,
        /// Color the points by this column
        #[arg(long)]
        hue: Option<String>,
        /// Draw a least squares line (one per hue group)
        #[arg(long)]
        fit: bool,
        #[command(flatten)]
        out: Output,
    },

    /// Bar chart: row counts per category, or the mean of -y per category
    #[command(alias = "barplot")]
    Bar {
        /// CSV file to read
        file: PathBuf,
        /// Category column
        #[arg(short)]
        x: String,
        /// Numeric column to average (leave out to count rows)
        #[arg(short)]
        y: Option<String>,
        /// Split the bars by this column (stacked for counts, side by side for means)
        #[arg(long, alias = "group", short = 'g')]
        hue: Option<String>,
        #[command(flatten)]
        out: Output,
    },

    /// Histogram of a numeric column
    #[command(alias = "histogram")]
    Hist {
        /// CSV file to read
        file: PathBuf,
        #[arg(short)]
        x: String,
        /// Overlay one histogram per value of this column
        #[arg(long)]
        hue: Option<String>,
        /// Number of bins (picked from the data if left out)
        #[arg(short, long)]
        bins: Option<usize>,
        #[command(flatten)]
        out: Output,
    },

    /// Line chart, y is averaged when an x value repeats
    Line {
        /// CSV file to read
        file: PathBuf,
        #[arg(short)]
        x: String,
        #[arg(short)]
        y: String,
        /// One line per value of this column
        #[arg(long)]
        hue: Option<String>,
        #[command(flatten)]
        out: Output,
    },

    /// Box plot of a numeric column, optionally split by a category column
    #[command(name = "box", alias = "boxplot")]
    Box {
        /// CSV file to read
        file: PathBuf,
        /// Numeric column
        #[arg(short)]
        y: String,
        /// Category column, one box per value
        #[arg(short)]
        x: Option<String>,
        #[command(flatten)]
        out: Output,
    },

    /// Correlation heatmap of numeric columns
    #[command(alias = "heatmap")]
    Corr {
        /// CSV file to read
        file: PathBuf,
        /// Columns to include, all numeric columns if left out
        columns: Vec<String>,
        #[command(flatten)]
        out: Output,
    },

    /// Summary statistics (count, mean, std, quartiles...) for numeric columns
    Describe {
        /// CSV file to read
        file: PathBuf,
        /// Columns to describe, all numeric columns if left out
        columns: Vec<String>,
    },
}

#[derive(Args)]
struct Output {
    /// Where to save the plot (.svg or .png)
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Use this instead of the generated title
    #[arg(long)]
    title: Option<String>,
    /// Image size in pixels
    #[arg(long, default_value = "1200x800", value_parser = parse_size)]
    size: (u32, u32),
}

impl Output {
    fn save(self, mut fig: impl Figure, default_name: &str) -> Result<()> {
        if let Some(title) = self.title {
            *fig.title_mut() = title;
        }
        let path = self
            .output
            .unwrap_or_else(|| PathBuf::from(format!("{default_name}.svg")));
        plot::save(&fig, &path, self.size)
    }
}

fn parse_size(s: &str) -> Result<(u32, u32), String> {
    let err = || format!("expected WIDTHxHEIGHT like 1200x800, got '{s}'");
    let (w, h) = s.split_once(['x', 'X']).ok_or_else(err)?;
    let w: u32 = w.trim().parse().map_err(|_| err())?;
    let h: u32 = h.trim().parse().map_err(|_| err())?;
    if w < 300 || h < 200 {
        return Err("that's too small to fit a chart, try at least 300x200".into());
    }
    Ok((w, h))
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Scatter {
            file,
            x,
            y,
            hue,
            fit,
            out,
        } => {
            let table = Table::load(&file)?;
            out.save(
                Scatter::new(&table, &x, &y, hue.as_deref(), fit)?,
                "scatter",
            )
        }
        Command::Bar {
            file,
            x,
            y,
            hue,
            out,
        } => {
            let table = Table::load(&file)?;
            out.save(Bar::new(&table, &x, y.as_deref(), hue.as_deref())?, "bar")
        }
        Command::Hist {
            file,
            x,
            hue,
            bins,
            out,
        } => {
            let table = Table::load(&file)?;
            out.save(Hist::new(&table, &x, hue.as_deref(), bins)?, "hist")
        }
        Command::Line {
            file,
            x,
            y,
            hue,
            out,
        } => {
            let table = Table::load(&file)?;
            out.save(Line::new(&table, &x, &y, hue.as_deref())?, "line")
        }
        Command::Box { file, y, x, out } => {
            let table = Table::load(&file)?;
            out.save(BoxPlot::new(&table, &y, x.as_deref())?, "box")
        }
        Command::Corr { file, columns, out } => {
            let table = Table::load(&file)?;
            out.save(Corr::new(&table, &columns)?, "corr")
        }
        Command::Describe { file, columns } => {
            let table = Table::load(&file)?;
            describe::run(&table, &columns)
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}
