fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = <provider_tui::cli::Cli as clap::Parser>::parse();
    let mut app = provider_tui::cli::into_app(cli)?;
    ratatui::run(|terminal| {
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(app.run_terminal(terminal))
    })?;
    Ok(())
}
