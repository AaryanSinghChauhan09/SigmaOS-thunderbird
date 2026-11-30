#![forbid(unsafe_code)]
//! SigmaOS Thunderbird integration: account and profile management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThunderbirdError {
    #[error("account not found: {0}")]
    AccountNotFound(String),
    #[error("invalid email: {0}")]
    InvalidEmail(String),
    #[error("duplicate account: {0}")]
    DuplicateAccount(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AccountType {
    IMAP,
    POP3,
    SMTP,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThunderbirdAccount {
    pub id: String,
    pub email: String,
    pub server: String,
    pub account_type: AccountType,
    pub is_default: bool,
}
impl ThunderbirdAccount {
    pub fn new(
        id: &str,
        email: &str,
        server: &str,
        account_type: AccountType,
    ) -> Result<Self, ThunderbirdError> {
        if !email.contains('@') {
            return Err(ThunderbirdError::InvalidEmail(email.into()));
        }
        Ok(Self {
            id: id.into(),
            email: email.into(),
            server: server.into(),
            account_type,
            is_default: false,
        })
    }
    pub fn set_default(&mut self) {
        self.is_default = true;
    }
}

pub struct ThunderbirdManager {
    accounts: Vec<ThunderbirdAccount>,
}
impl ThunderbirdManager {
    pub fn new() -> Self {
        Self { accounts: vec![] }
    }
    pub fn add_account(&mut self, a: ThunderbirdAccount) -> Result<(), ThunderbirdError> {
        if self.accounts.iter().any(|x| x.id == a.id) {
            return Err(ThunderbirdError::DuplicateAccount(a.id));
        }
        self.accounts.push(a);
        Ok(())
    }
    pub fn get_account(&self, id: &str) -> Result<&ThunderbirdAccount, ThunderbirdError> {
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| ThunderbirdError::AccountNotFound(id.into()))
    }
    pub fn default_account(&self) -> Option<&ThunderbirdAccount> {
        self.accounts.iter().find(|a| a.is_default)
    }
    pub fn list_accounts(&self) -> &[ThunderbirdAccount] {
        &self.accounts
    }
}
impl Default for ThunderbirdManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_account_aaa() {
        // Arrange
        let mut mgr = ThunderbirdManager::new();
        let a = ThunderbirdAccount::new(
            "work",
            "user@example.com",
            "imap.example.com",
            AccountType::IMAP,
        )
        .unwrap();
        // Act
        mgr.add_account(a).unwrap();
        // Assert
        assert_eq!(mgr.list_accounts().len(), 1);
    }
    #[test]
    fn test_default_account_aaa() {
        // Arrange
        let mut mgr = ThunderbirdManager::new();
        let mut a = ThunderbirdAccount::new(
            "personal",
            "me@mail.com",
            "imap.mail.com",
            AccountType::IMAP,
        )
        .unwrap();
        a.set_default();
        mgr.add_account(a).unwrap();
        // Act
        let def = mgr.default_account();
        // Assert
        assert!(def.is_some());
        assert_eq!(def.unwrap().email, "me@mail.com");
    }
    #[test]
    fn test_invalid_email_aaa() {
        // Arrange / Act
        let result = ThunderbirdAccount::new("bad", "not-an-email", "server", AccountType::POP3);
        // Assert
        assert!(matches!(result, Err(ThunderbirdError::InvalidEmail(_))));
    }
    #[test]
    fn test_duplicate_account_aaa() {
        // Arrange
        let mut mgr = ThunderbirdManager::new();
        mgr.add_account(
            ThunderbirdAccount::new("a1", "x@y.com", "srv", AccountType::IMAP).unwrap(),
        )
        .unwrap();
        // Act
        let result = mgr.add_account(
            ThunderbirdAccount::new("a1", "z@y.com", "srv", AccountType::IMAP).unwrap(),
        );
        // Assert
        assert!(matches!(result, Err(ThunderbirdError::DuplicateAccount(_))));
    }

    #[test]
    fn test_account_type_values_aaa() {
        // Arrange / Assert
        assert_eq!(AccountType::IMAP, AccountType::IMAP);
        assert_ne!(AccountType::POP3, AccountType::SMTP);
    }

    #[test]
    fn test_account_not_default_initially_aaa() {
        // Arrange / Act
        let a = ThunderbirdAccount::new("id1", "u@x.com", "imap.x.com", AccountType::IMAP).unwrap();
        // Assert
        assert!(!a.is_default);
        assert_eq!(a.server, "imap.x.com");
    }

    #[test]
    fn test_get_account_not_found_aaa() {
        // Arrange
        let mgr = ThunderbirdManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_account("missing"),
            Err(ThunderbirdError::AccountNotFound(_))
        ));
    }

    #[test]
    fn test_multiple_accounts_listed_aaa() {
        // Arrange
        let mut mgr = ThunderbirdManager::new();
        // Act
        mgr.add_account(ThunderbirdAccount::new("a", "a@x.com", "s", AccountType::IMAP).unwrap())
            .unwrap();
        mgr.add_account(ThunderbirdAccount::new("b", "b@x.com", "s", AccountType::POP3).unwrap())
            .unwrap();
        // Assert
        assert_eq!(mgr.list_accounts().len(), 2);
    }
}
