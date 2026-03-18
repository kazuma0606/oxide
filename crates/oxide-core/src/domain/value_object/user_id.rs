//domain/value_object/user_id.rs
// UserId タイプセーフID
// 2025/7/8

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(pub String);

impl UserId {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_id_new() {
        let id = UserId::new("user-123".to_string());
        assert_eq!(id.value(), "user-123");
    }

    #[test]
    fn test_user_id_display() {
        let id = UserId::new("user-456".to_string());
        assert_eq!(format!("{}", id), "user-456");
    }
}
