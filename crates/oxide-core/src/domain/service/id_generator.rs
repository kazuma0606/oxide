//domain/service/id_generator.rs
// IdGenerator インターフェース（Domain はトレイト定義のみ、実装は Infrastructure）
// 2025/7/8

pub trait IdGeneratorInterface {
    fn generate(&self) -> String;
}
