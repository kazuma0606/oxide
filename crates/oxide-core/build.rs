fn main() {
    // gRPC feature が有効な場合のみ proto をビルド（スコープ外のためデフォルトは無効）
    if std::env::var("CARGO_FEATURE_GRPC").is_ok() {
        prost_build::compile_protos(&["proto/hello.proto"], &["proto"]).unwrap();
        println!("cargo:rerun-if-changed=proto/hello.proto");
    }
}
