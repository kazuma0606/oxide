//domain/value_object/user_name.rs
// UserName バリューオブジェクト
// 2025/7/8

use crate::domain::error::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq)]
pub struct UserName(pub String);

impl UserName {
    pub fn new(value: String) -> DomainResult<Self> {
        if value.trim().is_empty() {
            return Err(DomainError::InvalidUserName {
                name: value,
                reason: "User name cannot be empty".to_string(),
            });
        }
        Ok(Self(value))
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_name_success() {
        let name = UserName::new("John Doe".to_string()).unwrap();
        assert_eq!(name.value(), "John Doe");
    }

    #[test]
    fn test_user_name_empty() {
        let result = UserName::new("".to_string());
        assert!(matches!(result, Err(DomainError::InvalidUserName { .. })));
    }

    #[test]
    fn test_user_name_whitespace_only() {
        let result = UserName::new("   ".to_string());
        assert!(matches!(result, Err(DomainError::InvalidUserName { .. })));
    }
}
