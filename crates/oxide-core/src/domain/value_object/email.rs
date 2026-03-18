//domain/value_object/email.rs
// Email バリューオブジェクト
// 2025/7/8

use crate::domain::error::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq)]
pub struct Email(pub String);

impl Email {
    pub fn new(value: String) -> DomainResult<Self> {
        if value.is_empty() {
            return Err(DomainError::InvalidEmail {
                email: value,
                reason: "Email cannot be empty".to_string(),
            });
        }
        if !Self::is_valid_format(&value) {
            return Err(DomainError::InvalidEmail {
                email: value,
                reason: "Invalid email format".to_string(),
            });
        }
        Ok(Self(value))
    }
    fn is_valid_format(value: &str) -> bool {
        // 簡易なメールアドレス形式チェック
        value.contains('@') && value.contains('.')
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_success() {
        let email = Email::new("user@example.com".to_string()).unwrap();
        assert_eq!(email.value(), "user@example.com");
    }

    #[test]
    fn test_email_empty() {
        let result = Email::new("".to_string());
        assert!(matches!(result, Err(DomainError::InvalidEmail { .. })));
    }

    #[test]
    fn test_email_invalid_format_no_at() {
        let result = Email::new("invalid-email.com".to_string());
        assert!(matches!(result, Err(DomainError::InvalidEmail { .. })));
    }

    #[test]
    fn test_email_invalid_format_no_dot() {
        let result = Email::new("user@example".to_string());
        assert!(matches!(result, Err(DomainError::InvalidEmail { .. })));
    }
}
