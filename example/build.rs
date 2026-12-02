use std::path::PathBuf;

fn main() {
    let mut prost_build = prost_build::Config::new();

    let proto_source_files = protos();
    for entry in &proto_source_files {
        println!("cargo:rerun-if-changed={}", entry.display());
    }

    prost_build
        .service_generator(twirp_build::service_generator())
        .type_attribute(".", "#[derive(serde::Serialize,serde::Deserialize)]")
        .extern_path(".google.protobuf.Timestamp", "::prost_types::Timestamp")
        .field_attribute(
            ".service.haberdash.v1.MakeHatResponse.timestamp",
            "#[serde(default, serialize_with = \"example::serialize_timestamp\", deserialize_with = \"example::deserialize_timestamp\")]",
        )
        .compile_protos(&proto_source_files, &["./proto"])
        .expect("error compiling protos");
}

fn protos() -> Vec<PathBuf> {
    glob::glob("./proto/**/*.proto")
        .expect("io error finding proto files")
        .flatten()
        .collect()
}
