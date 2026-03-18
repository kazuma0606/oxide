//domain/value_object/birth_date.rs
// BirthDate バリューオブジェクト
// 2025/7/8

use crate::domain::error::{DomainError, DomainResult};
use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq)]
pub struct BirthDate(pub String);

impl BirthDate {
    pub fn new(value: String) -> DomainResult<Self> {
        // 厳密な日付フォーマットチェック（YYYY-MM-DD）
        if NaiveDate::parse_from_str(&value, "%Y-%m-%d").is_err() {
            return Err(DomainError::EntityValidationFailed {
                entity: "User".to_string(),
                field: "birth_date".to_string(),
                message: "Invalid birth date format (expected YYYY-MM-DD)".to_string(),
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
    fn test_birth_date_success() {
        let birth_date = BirthDate::new("1990-01-01".to_string()).unwrap();
        assert_eq!(birth_date.value(), "1990-01-01");
    }

    #[test]
    fn test_birth_date_invalid_format() {
        let result = BirthDate::new("01-01-1990".to_string());
        assert!(matches!(result, Err(DomainError::EntityValidationFailed { .. })));
    }

    #[test]
    fn test_birth_date_invalid_date() {
        let result = BirthDate::new("2025-02-30".to_string());
        assert!(result.is_err());
    }
}
