use std::error::Error;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::process::ExitCode;

use ledger_core::Ledger;

const USAGE: &str = "cách dùng:
  ledger <file> open <tên>
  ledger <file> deposit <tên> <số tiền>
  ledger <file> transfer <từ> <đến> <số tiền>
  ledger <file> balances";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        [path, "balances"] => print_balances(path),
        [path, operation @ ..] if !operation.is_empty() => record(path, operation),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lỗi: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_balances(path: &str) -> Result<(), Box<dyn Error>> {
    let mut file = OpenOptions::new().read(true).open(path)?;
    file.lock_shared()?;
    let mut journal = String::new();
    file.read_to_string(&mut journal)?;
    for (name, balance) in replay(&journal)?.accounts() {
        println!("{name} {balance}");
    }
    Ok(())
}

fn record(path: &str, operation: &[&str]) -> Result<(), Box<dyn Error>> {
    let creates = operation[0] == "open";
    if creates {
        // Thử trên sổ trống trước, để lệnh sai không để lại file rỗng.
        apply(&mut Ledger::default(), operation)?;
    }
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(creates)
        .open(path)?;
    // Khóa trước khi đọc, để hai lệnh chạy cùng lúc không tiêu cùng một số dư.
    file.lock()?;
    let mut journal = String::new();
    file.read_to_string(&mut journal)?;
    let mut ledger = replay(&journal)?;
    apply(&mut ledger, operation)?;
    file.write_all(format!("{}\n", operation.join(" ")).as_bytes())?;
    file.sync_all()?;
    Ok(())
}

/// Chạy lại từng dòng nhật ký để dựng lại sổ cái.
fn replay(journal: &str) -> Result<Ledger, Box<dyn Error>> {
    // Dòng cuối thiếu xuống dòng có thể là số tiền bị ghi dở, ví dụ 100 thay vì 1000.
    if !journal.is_empty() && !journal.ends_with('\n') {
        return Err(format!("dòng {} của file bị ghi dở", journal.lines().count()).into());
    }
    let mut ledger = Ledger::default();
    for (index, line) in journal.split_terminator('\n').enumerate() {
        let words: Vec<&str> = line.split(' ').collect();
        apply(&mut ledger, &words)
            .map_err(|error| format!("dòng {} của file bị hỏng: {error}", index + 1))?;
    }
    Ok(ledger)
}

fn apply(ledger: &mut Ledger, operation: &[&str]) -> Result<(), Box<dyn Error>> {
    match operation {
        ["open", name] => ledger.open(name)?,
        ["deposit", name, amount] => ledger.deposit(name, parse_amount(amount)?)?,
        ["transfer", from, to, amount] => ledger.transfer(from, to, parse_amount(amount)?)?,
        _ => return Err(format!("không hiểu {:?}\n{USAGE}", operation.join(" ")).into()),
    }
    Ok(())
}

fn parse_amount(text: &str) -> Result<u64, String> {
    text.parse()
        .map_err(|_| format!("số tiền {text:?} không hợp lệ"))
}
