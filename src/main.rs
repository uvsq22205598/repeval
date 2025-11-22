use anyhow::Result;

mod cli;
mod config;
mod git_stats;
mod command_exec;
mod report;

fn main() -> Result<()> {
    let args = cli::parse_args();
    let config = config::load(&args.config_path)?;

    let stats = git_stats::analyze_all(&args.root_dir)?;
    let results = command_exec::run_all(&config)?;

    report::generate(&args.input_csv, &args.output_csv, &stats)?;

    Ok(())
}
