fn main() {
    println!("cargo:rerun-if-changed=recursos");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        // Sin la fecha adentro, el mismo código da siempre el mismo archivo y cualquiera puede comprobarlo.
        if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|e| e == "gnu") {
            println!("cargo:rustc-link-arg-bins=-Wl,--no-insert-timestamp");
        }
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
