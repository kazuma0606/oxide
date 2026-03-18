//domain/value_object/phone.rs
// Phone バリューオブジェクト
// 2025/7/8

use crate::domain::error::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq)]
pub struct Phone(pub String);

impl Phone {
    pub fn new(value: String) -> DomainResult<Self> {
        if value.is_empty() {
            return Err(DomainError::EntityValidationFailed {
                entity: "User".to_string(),
                field: "phone".to_string(),
                message: "Phone cannot be empty".to_string(),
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
    fn test_phone_success() {
        let phone = Phone::new("+81-90-1234-5678".to_string()).unwrap();
        assert_eq!(phone.value(), "+81-90-1234-5678");
    }

    #[test]
    fn test_phone_empty() {
        let result = Phone::new("".to_string());
        assert!(matches!(result, Err(DomainError::EntityValidationFailed { .. })));
    }
}
