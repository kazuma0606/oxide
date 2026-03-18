// infrastructure/utils/uuid_generator.rs
// UuidGenerator 実装（Domain の外部クレート依存を解消するため Infrastructure に配置）

use crate::domain::service::id_generator::IdGeneratorInterface;

pub struct UuidGenerator;

impl IdGeneratorInterface for UuidGenerator {
    fn generate(&self) -> String {
        uuid::Uuid::new_v4().to_string()
    }
}
