//domain/value_object/password.rs
// Password バリューオブジェクト
// 2025/7/8

use crate::domain::error::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq)]
pub struct Password(pub String);

impl Password {
    pub fn new(value: String) -> DomainResult<Self> {
        if value.len() < 8 {
            return Err(DomainError::InvalidPassword {
                reason: "Password must be at least 8 characters".to_string(),
            });
        }
        Ok(Self(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_success() {
        let password = Password::new("SecurePass123!".to_string()).unwrap();
        assert_eq!(password.0, "SecurePass123!");
    }

    #[test]
    fn test_password_minimum_length() {
        let password = Password::new("12345678".to_string()).unwrap();
        assert_eq!(password.0.len(), 8);
    }

    #[test]
    fn test_password_too_short() {
        let result = Password::new("short".to_string());
        assert!(matches!(result, Err(DomainError::InvalidPassword { .. })));
    }

    #[test]
    fn test_password_empty() {
        let result = Password::new("".to_string());
        assert!(matches!(result, Err(DomainError::InvalidPassword { .. })));
    }
}
