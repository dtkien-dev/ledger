use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum LedgerError {
    InvalidName(String),
    AccountExists(String),
    UnknownAccount(String),
    ZeroAmount,
    SameAccount,
    InsufficientFunds { available: u64, needed: u64 },
    TotalOverflow,
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(name) => {
                write!(f, "tên tài khoản {name:?} bị rỗng hoặc có khoảng trắng")
            }
            Self::AccountExists(name) => write!(f, "tài khoản {name:?} đã tồn tại"),
            Self::UnknownAccount(name) => write!(f, "không có tài khoản {name:?}"),
            Self::ZeroAmount => write!(f, "số tiền phải lớn hơn 0"),
            Self::SameAccount => write!(f, "không thể chuyển tiền cho chính mình"),
            Self::InsufficientFunds { available, needed } => {
                write!(f, "thiếu tiền: cần {needed} nhưng chỉ có {available}")
            }
            Self::TotalOverflow => write!(f, "tổng tiền của sổ vượt giới hạn"),
        }
    }
}

impl std::error::Error for LedgerError {}

#[derive(Debug, Default)]
pub struct Ledger {
    accounts: BTreeMap<String, u64>,
}

impl Ledger {
    pub fn open(&mut self, name: &str) -> Result<(), LedgerError> {
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(LedgerError::InvalidName(name.to_string()));
        }
        if self.accounts.contains_key(name) {
            return Err(LedgerError::AccountExists(name.to_string()));
        }
        self.accounts.insert(name.to_string(), 0);
        Ok(())
    }

    pub fn deposit(&mut self, name: &str, amount: u64) -> Result<(), LedgerError> {
        if amount == 0 {
            return Err(LedgerError::ZeroAmount);
        }
        let total = self.total();
        let balance = self.balance_mut(name)?;
        // Giữ tổng cả sổ trong u64 thì chuyển tiền không bao giờ làm tràn số dư.
        if total.checked_add(amount).is_none() {
            return Err(LedgerError::TotalOverflow);
        }
        *balance += amount;
        Ok(())
    }

    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<(), LedgerError> {
        if amount == 0 {
            return Err(LedgerError::ZeroAmount);
        }
        if from == to {
            return Err(LedgerError::SameAccount);
        }
        // Kiểm tra cả hai bên trước khi trừ tiền, để lỗi không làm mất tiền giữa chừng.
        let available = self.balance(from)?;
        self.balance(to)?;
        if available < amount {
            return Err(LedgerError::InsufficientFunds {
                available,
                needed: amount,
            });
        }
        *self.balance_mut(from)? -= amount;
        *self.balance_mut(to)? += amount;
        Ok(())
    }

    pub fn balance(&self, name: &str) -> Result<u64, LedgerError> {
        self.accounts
            .get(name)
            .copied()
            .ok_or_else(|| LedgerError::UnknownAccount(name.to_string()))
    }

    pub fn accounts(&self) -> impl Iterator<Item = (&str, u64)> {
        self.accounts
            .iter()
            .map(|(name, balance)| (name.as_str(), *balance))
    }

    pub fn total(&self) -> u64 {
        self.accounts.values().sum()
    }

    fn balance_mut(&mut self, name: &str) -> Result<&mut u64, LedgerError> {
        self.accounts
            .get_mut(name)
            .ok_or_else(|| LedgerError::UnknownAccount(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledger(accounts: &[(&str, u64)]) -> Ledger {
        let mut ledger = Ledger::default();
        for &(name, amount) in accounts {
            ledger.open(name).unwrap();
            if amount > 0 {
                ledger.deposit(name, amount).unwrap();
            }
        }
        ledger
    }

    fn balances(ledger: &Ledger) -> Vec<(&str, u64)> {
        ledger.accounts().collect()
    }

    #[test]
    fn accounts_start_empty_and_are_listed_in_order() {
        assert_eq!(
            balances(&ledger(&[("binh", 0), ("an", 0)])),
            [("an", 0), ("binh", 0)]
        );
    }

    #[test]
    fn open_rejects_bad_and_duplicate_names() {
        let mut l = ledger(&[("an", 5)]);
        for name in ["", "a b", "a\nb", "a\tb"] {
            assert_eq!(l.open(name), Err(LedgerError::InvalidName(name.into())));
        }
        assert_eq!(l.open("an"), Err(LedgerError::AccountExists("an".into())));
        assert_eq!(balances(&l), [("an", 5)]);
    }

    #[test]
    fn deposit_rejects_bad_requests_without_changing_balances() {
        let mut l = ledger(&[("an", u64::MAX - 1), ("binh", 1)]);
        assert_eq!(l.deposit("an", 0), Err(LedgerError::ZeroAmount));
        assert_eq!(
            l.deposit("chi", 1),
            Err(LedgerError::UnknownAccount("chi".into()))
        );
        // Số dư của binh còn chỗ, nhưng tổng cả sổ đã chạm trần.
        assert_eq!(l.deposit("binh", 1), Err(LedgerError::TotalOverflow));
        assert_eq!(balances(&l), [("an", u64::MAX - 1), ("binh", 1)]);
    }

    #[test]
    fn transfer_moves_money_and_keeps_the_total() {
        for (from, to, amount, expected) in [(100, 0, 40, (60, 40)), (100, 5, 100, (0, 105))] {
            let mut l = ledger(&[("an", from), ("binh", to)]);
            l.transfer("an", "binh", amount).unwrap();
            assert_eq!(balances(&l), [("an", expected.0), ("binh", expected.1)]);
            assert_eq!(l.total(), from + to);
        }
    }

    #[test]
    fn transfer_rejects_bad_requests_without_changing_balances() {
        let mut l = ledger(&[("an", 10), ("binh", 0)]);
        let unknown = || LedgerError::UnknownAccount("chi".into());
        assert_eq!(l.transfer("an", "binh", 0), Err(LedgerError::ZeroAmount));
        assert_eq!(l.transfer("an", "an", 1), Err(LedgerError::SameAccount));
        assert_eq!(l.transfer("an", "chi", 1), Err(unknown()));
        assert_eq!(l.transfer("chi", "an", 1), Err(unknown()));
        assert_eq!(
            l.transfer("an", "binh", 11),
            Err(LedgerError::InsufficientFunds {
                available: 10,
                needed: 11
            })
        );
        assert_eq!(balances(&l), [("an", 10), ("binh", 0)]);
    }
}
