// Compiles the C shim against llama.cpp's headers and links the static
// libraries. ZENVI_LLAMA_BUILD_DIR points at a cmake build directory, so the
// same crate links against the host build and the arm64 NDK build.
fn main() {
    println!("cargo:rerun-if-env-changed=ZENVI_LLAMA_BUILD_DIR");
    println!("cargo:rustc-check-cfg=cfg(zenvi_llama)");

    // Without a llama.cpp build directory the crate still compiles and its
    // command-line tests still run; only the linked engine is left out. That
    // keeps the everyday test gate green on a machine with no llama.cpp build.
    let Ok(dir) = std::env::var("ZENVI_LLAMA_BUILD_DIR") else {
        println!(
            "cargo:warning=ZENVI_LLAMA_BUILD_DIR is not set: building without the linked llama.cpp engine"
        );
        return;
    };
    println!("cargo:rustc-cfg=zenvi_llama");
    let include = std::env::var("ZENVI_LLAMA_INCLUDE_DIR")
        .unwrap_or_else(|_| dir.replace("/build-host", "").replace("/build-android", "") + "/include");

    println!("cargo:rustc-link-search=native={dir}/src");
    println!("cargo:rustc-link-search=native={dir}/ggml/src");
    println!("cargo:rustc-link-lib=static=llama");
    println!("cargo:rustc-link-lib=static=ggml");
    println!("cargo:rustc-link-lib=static=ggml-base");
    println!("cargo:rustc-link-lib=static=ggml-cpu");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-lib=dylib=m");

    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("android") {
        println!("cargo:rustc-link-lib=log");
    } else {
        // The host build of ggml uses OpenMP.
        println!("cargo:rustc-link-lib=dylib=gomp");
    }

    let ggml_include = std::env::var("ZENVI_GGML_INCLUDE_DIR")
        .unwrap_or_else(|_| format!("{include}/../ggml/include"));

    cc::Build::new()
        .file("shim/zenvi_llama.c")
        .include(&include)
        .include(&ggml_include)
        .warnings(false)
        .compile("zenvi_llama_shim");
}
