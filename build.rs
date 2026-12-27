fn main() {
    let (resource, icon) = ("packaging/windows/wincast.rc", "packaging/wincast.ico");
    println!("cargo::rerun-if-changed={resource}");
    println!("cargo::rerun-if-changed={icon}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile(resource, embed_resource::ParamsIncludeDirs(["packaging/windows"]))
            .manifest_optional()
            .unwrap();
    }
}
