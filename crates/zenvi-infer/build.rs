// Compiles the C shim against llama.cpp's headers and links the static
// libraries. ZENVI_LLAMA_BUILD_DIR points at a cmake build directory, so the
// same crate links against the host build and the arm64 NDK build.
fn main() {
    println!("cargo:rerun-if-env-changed=ZENVI_LLAMA_BUILD_DIR");
    println!("cargo:rerun-if-env-changed=ZENVI_PROBE_CXX");
    println!("cargo:rerun-if-env-changed=ZENVI_LLAMA_SHARED_DIR");
    println!("cargo:rustc-check-cfg=cfg(zenvi_llama)");
    println!("cargo:rustc-check-cfg=cfg(zenvi_probe)");

    // The probe build links the C++ runtime and nothing else, so a crash can be
    // split between the runtime and the engine. See shim/zenvi_probe.cpp.
    if std::env::var("ZENVI_PROBE_CXX").is_ok() {
        println!("cargo:rustc-cfg=zenvi_probe");
        let target = std::env::var("TARGET").unwrap_or_default();
        if target.contains("android") {
            if let Ok(ndk) = std::env::var("ANDROID_NDK_HOME")
                .or_else(|_| std::env::var("NDK_HOME"))
                .or_else(|_| std::env::var("ANDROID_NDK_ROOT"))
            {
                let host = if cfg!(target_os = "macos") { "darwin-x86_64" } else { "linux-x86_64" };
                println!(
                    "cargo:rustc-link-search=native={ndk}/toolchains/llvm/prebuilt/{host}/sysroot/usr/lib/{target}"
                );
            }
            println!("cargo:rustc-link-lib=dylib=c++_shared");
            println!("cargo:rustc-link-lib=dylib=log");
        } else {
            println!("cargo:rustc-link-lib=dylib=stdc++");
        }
        cc::Build::new()
            .cpp(true)
            .file("shim/zenvi_probe.cpp")
            .warnings(false)
            .compile("zenvi_probe_shim");
        return;
    }

    // Without a llama.cpp build directory the crate still compiles and its
    // command-line tests still run; only the linked engine is left out. That
    // keeps the everyday test gate green on a machine with no llama.cpp build.
    // A shared build: llama.cpp and its CPU backends travel as libraries beside
    // the app, so ggml can pick the backend that matches the phone's CPU.
    if let Ok(shared) = std::env::var("ZENVI_LLAMA_SHARED_DIR") {
        let target = std::env::var("TARGET").unwrap_or_default();
        if !target.contains("android") && std::env::var("ZENVI_LLAMA_LINK_HOST").is_err() {
            println!("cargo:warning=host build: shared llama.cpp is left out");
            return;
        }
        println!("cargo:rustc-cfg=zenvi_llama");
        // On Android the engine travels as its own libraries and is loaded at
        // first use instead of being linked into the app. A linked engine runs
        // llama.cpp's static initialisers at process start, before any of our
        // code, so a fault there stops the app from opening with nothing
        // recorded. Loaded on demand, the same fault happens at a moment the
        // app can mark. See the top of shim/zenvi_llama.c.
        let android = target.contains("android");
        if android {
            println!("cargo:rustc-check-cfg=cfg(zenvi_llama_dlopen)");
            println!("cargo:rustc-cfg=zenvi_llama_dlopen");
        } else {
            println!("cargo:rustc-link-search=native={shared}");
            println!("cargo:rustc-link-lib=dylib=llama");
            println!("cargo:rustc-link-lib=dylib=ggml");
            println!("cargo:rustc-link-lib=dylib=ggml-base");
        }
        let include = std::path::Path::new(&shared)
            .parent()
            .and_then(|p| p.parent())
            .map(|p| format!("{}/include", p.display()))
            .unwrap_or_else(|| format!("{shared}/../include"));
        let ggml_include = format!("{include}/../ggml/include");
        if target.contains("android") {
            if let Ok(ndk) = std::env::var("ANDROID_NDK_HOME")
                .or_else(|_| std::env::var("NDK_HOME"))
                .or_else(|_| std::env::var("ANDROID_NDK_ROOT"))
            {
                let host = if cfg!(target_os = "macos") { "darwin-x86_64" } else { "linux-x86_64" };
                println!(
                    "cargo:rustc-link-search=native={ndk}/toolchains/llvm/prebuilt/{host}/sysroot/usr/lib/{target}"
                );
            }
            println!("cargo:rustc-link-lib=dylib=c++_shared");
            println!("cargo:rustc-link-lib=dylib=log");
        } else {
            println!("cargo:rustc-link-lib=dylib=stdc++");
        }
        let mut shim = cc::Build::new();
        shim.file("shim/zenvi_llama.c")
            .include(&include)
            .include(&ggml_include)
            .warnings(false);
        if android {
            shim.define("ZENVI_LLAMA_DLOPEN", None);
        }
        shim.compile("zenvi_llama_shim");
        return;
    }

    let Ok(dir) = std::env::var("ZENVI_LLAMA_BUILD_DIR") else {
        println!(
            "cargo:warning=ZENVI_LLAMA_BUILD_DIR is not set: building without the linked llama.cpp engine"
        );
        return;
    };
    let target = std::env::var("TARGET").unwrap_or_default();
    // The host llama.cpp build is not position independent, so it cannot go
    // into the shared library the desktop build also produces. Host linking is
    // therefore opt-in, for the test that proves the engine works; Android
    // always links, because that is the only way a phone can run a model.
    if !target.contains("android") && std::env::var("ZENVI_LLAMA_LINK_HOST").is_err() {
        println!(
            "cargo:warning=host build: the linked engine is left out; set ZENVI_LLAMA_LINK_HOST=1 to link it"
        );
        return;
    }
    println!("cargo:rustc-cfg=zenvi_llama");
    // The build directory sits directly under the source tree, so the source
    // root is its parent whatever the directory is called.
    let include = std::env::var("ZENVI_LLAMA_INCLUDE_DIR").unwrap_or_else(|_| {
        let source = std::path::Path::new(&dir)
            .parent()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| dir.clone());
        format!("{source}/include")
    });

    println!("cargo:rustc-link-search=native={dir}/src");
    println!("cargo:rustc-link-search=native={dir}/ggml/src");
    println!("cargo:rustc-link-lib=static=llama");
    println!("cargo:rustc-link-lib=static=ggml");
    println!("cargo:rustc-link-lib=static=ggml-base");
    println!("cargo:rustc-link-lib=static=ggml-cpu");
    println!("cargo:rustc-link-lib=dylib=m");

    if target.contains("android") {
        // llama.cpp is C++, so the app needs a C++ runtime. The shared one is
        // the NDK's supported route; build-android.sh copies libc++_shared.so
        // into the APK beside the app library.
        // The static C++ runtime lives in the NDK sysroot, and rustc passes
        // -l straight to the linker, so the directory has to be named here.
        let ndk = std::env::var("ANDROID_NDK_HOME")
            .or_else(|_| std::env::var("NDK_HOME"))
            .or_else(|_| std::env::var("ANDROID_NDK_ROOT"));
        match ndk {
            Ok(ndk) => {
                let host = if cfg!(target_os = "macos") { "darwin-x86_64" } else { "linux-x86_64" };
                println!(
                    "cargo:rustc-link-search=native={ndk}/toolchains/llvm/prebuilt/{host}/sysroot/usr/lib/{target}"
                );
                println!("cargo:rustc-link-lib=dylib=c++_shared");
            }
            Err(_) => {
                // No NDK path to point at: fall back to the shared runtime,
                // which the toolchain finds on its own and the APK must ship.
                println!("cargo:rustc-link-lib=dylib=c++_shared");
            }
        }
        println!("cargo:rustc-link-lib=dylib=log");
    } else {
        println!("cargo:rustc-link-lib=dylib=stdc++");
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
