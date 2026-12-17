#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("The scheduled launcher requires Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
fn main() {
    use std::{
        env, io,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    fn launch() -> io::Result<std::process::Output> {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut args = env::args_os().skip(1);
        let Some(config) = args.next().filter(|_| args.next().is_none()) else {
            return Err(io::Error::other("expected one config path"));
        };
        Command::new(env::current_exe()?.with_file_name("confecci.exe"))
            .args(["shuffle", "--config"])
            .arg(config)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
    }
    let (code, error) = match launch() {
        Ok(out) if out.status.success() => return,
        Ok(out) => (out.status.code().unwrap_or(1), out.stderr),
        Err(e) => (1, e.to_string().into_bytes()),
    };
    if let Some(base) = env::var_os("LOCALAPPDATA") {
        let dir = std::path::PathBuf::from(base).join("Confecci");
        if std::fs::create_dir_all(&dir).is_ok() {
            let _ = log_error(&dir.join("schedule.log"), code, &error);
        }
    }
    std::process::exit(code);
}

#[cfg(any(windows, test))]
const LIMIT: usize = 64 * 1024;

#[cfg(any(windows, test))]
fn log_error(path: &std::path::Path, code: i32, error: &[u8]) -> std::io::Result<()> {
    use std::{
        fs::OpenOptions,
        io::{Seek, SeekFrom, Write},
        time::{SystemTime, UNIX_EPOCH},
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut entry = format!("[{now}] shuffle exit {code}\n").into_bytes();
    entry.extend_from_slice(&error[error.len().saturating_sub(8192)..]);
    entry.push(b'\n');
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)?;
    file.try_lock()?;
    if file.metadata()?.len() + entry.len() as u64 > LIMIT as u64 {
        file.set_len(0)?;
    }
    file.seek(SeekFrom::End(0))?;
    file.write_all(&entry)
}

#[test]
fn oversized_errors_and_repeated_failures_stay_bounded() {
    let path = std::env::temp_dir().join(format!("confecci-log-{}", rand::random::<u64>()));
    for code in 1..=24 {
        log_error(&path, code, &vec![b'x'; LIMIT * 2]).unwrap();
    }
    let bytes = std::fs::read_to_string(&path).unwrap();
    assert!(bytes.len() <= LIMIT && bytes.contains("exit 24"));
    std::fs::remove_file(path).unwrap();
}
