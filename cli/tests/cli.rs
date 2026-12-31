//! Chạy lệnh `ledger` thật trên file tạm.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn command(path: &Path, operation: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ledger"));
    command.arg(path).args(operation.split(' '));
    command
}

fn ok(path: &Path, operation: &str) -> String {
    let output = command(path, operation).output().unwrap();
    assert!(output.status.success(), "{operation}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn fails(path: &Path, operation: &str) -> String {
    let output = command(path, operation).output().unwrap();
    assert!(!output.status.success(), "{operation}: {output:?}");
    String::from_utf8(output.stderr).unwrap()
}

/// Đường dẫn file riêng cho mỗi test, chưa tồn tại.
fn new_path(test: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_file(&path);
    path
}

#[test]
fn balances_survive_between_runs() {
    let path = new_path("survive");
    for operation in [
        "open an",
        "open binh",
        "deposit an 100000",
        "transfer an binh 25000",
    ] {
        ok(&path, operation);
    }
    assert_eq!(ok(&path, "balances"), "an 75000\nbinh 25000\n");
}

#[test]
fn rejected_operations_leave_the_file_unchanged() {
    let path = new_path("rejected");
    let journal = "open an\nopen binh\ndeposit an 10\n";
    fs::write(&path, journal).unwrap();
    assert!(fails(&path, "transfer an binh 11").contains("thiếu tiền"));
    for operation in ["deposit an -5", "deposit an 1.5", "open an", "xoa an"] {
        fails(&path, operation);
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), journal);
}

#[test]
fn damaged_files_are_reported_and_left_alone() {
    let path = new_path("damaged");
    for (journal, line) in [
        ("open an\nrac\n", "dòng 2"),
        ("open an\n\n", "dòng 2"),
        ("open an\ndeposit an 100", "dòng 2"),
        ("open an\ndeposit an 5\ndeposit binh 5\n", "dòng 3"),
    ] {
        fs::write(&path, journal).unwrap();
        assert!(fails(&path, "balances").contains(line), "{journal:?}");
        assert!(fails(&path, "deposit an 1").contains(line), "{journal:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), journal);
    }
}

#[test]
fn only_a_valid_open_creates_the_file() {
    let path = new_path("missing");
    for operation in ["balances", "deposit an 5", "open", "open ", "open an binh"] {
        fails(&path, operation);
        assert!(!path.exists(), "{operation:?}");
    }
    ok(&path, "open an");
    assert!(path.exists());
}

#[test]
fn simultaneous_transfers_cannot_overspend() {
    let path = new_path("simultaneous");
    fs::write(&path, "open an\nopen binh\ndeposit an 5\n").unwrap();
    let children: Vec<_> = (0..20)
        .map(|_| {
            command(&path, "transfer an binh 1")
                .stderr(Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    let succeeded = children
        .into_iter()
        .map(|mut child| child.wait().unwrap().success())
        .filter(|success| *success)
        .count();
    assert_eq!(succeeded, 5);
    assert_eq!(ok(&path, "balances"), "an 0\nbinh 5\n");
}
