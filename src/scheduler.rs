use anyhow::{Context, Result, ensure};
use std::{path::Path, process::Command};

fn command(op: &str) -> Result<Command> {
    let root = std::env::var_os("SystemRoot").context("SystemRoot missing")?;
    let mut cmd =
        Command::new(Path::new(&root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        include_str!("scheduler.ps1"),
    ])
    .env("CONFECCI_OPERATION", op);
    Ok(cmd)
}
fn execute(cmd: &mut Command) -> Result<()> {
    let status = cmd.status().context("starting Windows PowerShell")?;
    ensure!(status.success(), "Task Scheduler command failed ({status})");
    Ok(())
}
pub fn register(config: &Path, minutes: u32) -> Result<()> {
    let exe = std::env::current_exe()?.with_file_name("confecci-silent.exe");
    ensure!(
        exe.is_file(),
        "missing {}. Keep both release executables together",
        exe.display()
    );
    let config = std::path::absolute(config)?;
    execute(
        command("register")?
            .env("CONFECCI_EXE", exe)
            .env("CONFECCI_CONFIG", config)
            .env("CONFECCI_MINUTES", minutes.to_string()),
    )
}
pub fn remove() -> Result<()> {
    execute(&mut command("remove")?)
}
pub fn status() -> Result<()> {
    execute(&mut command("status")?)
}
