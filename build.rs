fn main() {
    println!("cargo:rerun-if-changed=recursos");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        // El número de versión sale de Cargo.toml.
        let version = env!("CARGO_PKG_VERSION");
        let macros = [
            format!("VERSION={version}"),
            format!("VERSION_NUMERO={},0", version.replace('.', ",")),
        ];
        embed_resource::compile("recursos/mouser.rc", embed_resource::ParamsMacros(&macros))
            .manifest_required()
            .expect("no se pudieron incluir los iconos y el manifiesto");
    }
}
