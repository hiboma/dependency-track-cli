use serde::Serialize;
use tabled::{Table, Tabled};

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
}

pub fn print_table<T: Tabled>(items: &[T]) {
    if items.is_empty() {
        println!("No results found.");
        return;
    }
    let table = Table::new(items).to_string();
    println!("{table}");
}

pub fn print_json<T: Serialize>(value: &T) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(value)?;
    println!("{json}");
    Ok(())
}

pub fn print_single_table<T: Tabled>(item: &T) {
    let table = Table::new(std::iter::once(item)).to_string();
    println!("{table}");
}
