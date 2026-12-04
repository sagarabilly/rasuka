use anyhow::{bail, Result};

use crate::stats::{mean, quantile};
use crate::table::Table;

struct Summary {
    count: usize,
    mean: f64,
    std: f64,
    min: f64,
    q1: f64,
    median: f64,
    q3: f64,
    max: f64,
}

impl Summary {
    fn of(mut values: Vec<f64>) -> Option<Self> {
        if values.is_empty() {
            return None;
        }
        values.sort_by(f64::total_cmp);

        let n = values.len();
        let mean = mean(&values);
        // sample std (n - 1), same as pandas
        let std = if n > 1 {
            let ss: f64 = values.iter().map(|v| (v - mean).powi(2)).sum();
            (ss / (n - 1) as f64).sqrt()
        } else {
            f64::NAN
        };

        Some(Summary {
            count: n,
            mean,
            std,
            min: values[0],
            q1: quantile(&values, 0.25),
            median: quantile(&values, 0.5),
            q3: quantile(&values, 0.75),
            max: values[n - 1],
        })
    }
}

pub fn run(table: &Table, columns: &[String]) -> Result<()> {
    let mut stats: Vec<(String, Summary)> = Vec::new();

    if columns.is_empty() {
        // no columns given: use every numeric column
        for i in table.numeric_columns() {
            if let Some(s) = Summary::of(table.numbers(i)) {
                stats.push((table.name(i).to_string(), s));
            }
        }
        if stats.is_empty() {
            bail!("couldn't find any numeric columns");
        }
    } else {
        for name in columns {
            let idx = table.column(name)?;
            match Summary::of(table.numbers(idx)) {
                Some(s) => stats.push((name.clone(), s)),
                None => bail!("column '{name}' has no numeric values"),
            }
        }
    }

    print_table(&stats);
    Ok(())
}

fn print_table(stats: &[(String, Summary)]) {
    const LABELS: [&str; 7] = ["mean", "std", "min", "25%", "50%", "75%", "max"];

    let widths: Vec<usize> = stats.iter().map(|(name, _)| name.len().max(10)).collect();

    print!("{:<6}", "");
    for ((name, _), w) in stats.iter().zip(&widths) {
        print!("  {name:>w$}");
    }
    println!();

    print!("{:<6}", "count");
    for ((_, s), w) in stats.iter().zip(&widths) {
        print!("  {:>w$}", s.count);
    }
    println!();

    for (row, label) in LABELS.iter().enumerate() {
        print!("{label:<6}");
        for ((_, s), w) in stats.iter().zip(&widths) {
            let v = [s.mean, s.std, s.min, s.q1, s.median, s.q3, s.max][row];
            print!("  {v:>w$.3}");
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_tiny_inputs() {
        let s = Summary::of(vec![5.0]).unwrap();
        assert_eq!(s.q1, 5.0);
        assert_eq!(s.q3, 5.0);
        assert!(s.std.is_nan());

        let s = Summary::of(vec![3.0, 1.0]).unwrap();
        assert_eq!(s.median, 2.0);
        assert_eq!(s.min, 1.0);
        assert_eq!(s.max, 3.0);
    }

    #[test]
    fn empty_is_none() {
        assert!(Summary::of(vec![]).is_none());
    }
}
