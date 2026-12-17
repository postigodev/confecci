#![cfg(windows)]

use std::{fs, process::Command};

const LAUNCHER: &str = env!("CARGO_BIN_EXE_confecci-silent");
const CLI: &str = env!("CARGO_BIN_EXE_confecci");

fn subsystem(path: &str) -> u16 {
    let bytes = fs::read(path).unwrap();
    let pe = u32::from_le_bytes(bytes[60..64].try_into().unwrap()) as usize;
    let offset = pe + 24 + 68;
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

#[test]
fn windowless_launcher_propagates_failure_without_console_output() {
    assert_eq!(subsystem(LAUNCHER), 2);
    assert_eq!(subsystem(CLI), 3);
    let dir = std::env::temp_dir().join(format!("confecci test {}", rand::random::<u64>()));
    fs::create_dir(&dir).unwrap();
    let config = dir.join("invalid settings.toml");
    fs::write(&config, "[bad").unwrap();
    let direct = Command::new(CLI)
        .args(["shuffle", "--config"])
        .arg(&config)
        .output()
        .unwrap();
    assert!(!direct.status.success());
    assert!(String::from_utf8_lossy(&direct.stderr).contains("invalid config"));
    for _ in 0..3 {
        let output = Command::new(LAUNCHER)
            .arg(&config)
            .env("LOCALAPPDATA", &dir)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), direct.status.code());
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
    let log = fs::read_to_string(dir.join("Confecci/schedule.log")).unwrap();
    assert_eq!(log.matches("invalid config").count(), 3);
    assert!(log.contains("invalid settings.toml"));
    fs::remove_dir_all(dir).unwrap();
}
