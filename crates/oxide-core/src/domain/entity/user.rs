//domain/entity/user.rs
// User エンティティ + ビジネスロジック
// 2025/7/8

use crate::domain::value_object::{
    birth_date::BirthDate, email::Email, password::Password, phone::Phone, user_id::UserId,
    user_name::UserName,
};
use crate::domain::error::DomainResult;

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub name: UserName,
    pub password: Password,
    pub phone: Option<Phone>,
    pub birth_date: Option<BirthDate>,
}

impl User {
    pub fn new(
        id: UserId,
        email: Email,
        name: UserName,
        password: Password,
        phone: Option<Phone>,
        birth_date: Option<BirthDate>,
    ) -> DomainResult<Self> {
        // 追加のビジネスルールやバリデーションがあればここで実施
        Ok(User {
            id,
            email,
            name,
            password,
            phone,
            birth_date,
        })
    }

    pub fn get_id(&self) -> &UserId {
        &self.id
    }

    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn name(&self) -> &UserName {
        &self.name
    }

    pub fn password(&self) -> &Password {
        &self.password
    }

    pub fn phone(&self) -> Option<&Phone> {
        self.phone.as_ref()
    }

    pub fn birth_date(&self) -> Option<&BirthDate> {
        self.birth_date.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_new_success() {
        let id = UserId::new("user-1".to_string());
        let email = Email::new("user@example.com".to_string()).unwrap();
        let name = UserName::new("John Doe".to_string()).unwrap();
        let password = Password::new("SecurePass123!".to_string()).unwrap();
        let user = User::new(id, email, name, password, None, None);
        assert!(user.is_ok());
        let user = user.unwrap();
        assert_eq!(user.get_id().value(), "user-1");
        assert_eq!(user.email().value(), "user@example.com");
        assert_eq!(user.name().value(), "John Doe");
    }

    #[test]
    fn test_user_with_optional_fields() {
        let id = UserId::new("user-2".to_string());
        let email = Email::new("test@example.com".to_string()).unwrap();
        let name = UserName::new("Jane Doe".to_string()).unwrap();
        let password = Password::new("Password123!".to_string()).unwrap();
        let phone = Some(Phone::new("+81-90-1111-2222".to_string()).unwrap());
        let birth_date = Some(BirthDate::new("1995-05-15".to_string()).unwrap());
        let user = User::new(id, email, name, password, phone, birth_date).unwrap();
        assert_eq!(user.phone().unwrap().value(), "+81-90-1111-2222");
        assert_eq!(user.birth_date().unwrap().value(), "1995-05-15");
    }
}
