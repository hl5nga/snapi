use std::{env, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        build_swift();
    }
    tauri_build::build()
}

/// swift/AppleTranslate.swift 를 정적 라이브러리로 만들어 연결한다.
fn build_swift() {
    const SOURCE: &str = "swift/AppleTranslate.swift";
    println!("cargo:rerun-if-changed={SOURCE}");
    let out = env::var("OUT_DIR").unwrap();
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        other => other,
    }
    .to_string();
    // tauri.conf.json 의 minimumSystemVersion 과 맞춘다. 번역 API 는 실행 중에 버전을 확인한다.
    let target = format!("{arch}-apple-macosx13.0");
    let status = Command::new("xcrun")
        .args(["swiftc", "-emit-library", "-static", "-parse-as-library", "-O"])
        .args(["-swift-version", "5", "-module-name", "AppleTranslate"])
        .args(["-target", &target, "-o"])
        .arg(format!("{out}/libapple_translate.a"))
        .arg(SOURCE)
        .status()
        .expect("swiftc 실행 실패");
    assert!(status.success(), "{SOURCE} 컴파일 실패");

    let path = |args: &[&str]| {
        let output = Command::new("xcrun").args(args).output().expect("xcrun 실행 실패");
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    };
    let sdk = path(&["--show-sdk-path"]);
    let swiftc = path(&["--find", "swiftc"]);
    let toolchain = swiftc.trim_end_matches("/bin/swiftc");
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-search=native={sdk}/usr/lib/swift");
    println!("cargo:rustc-link-search=native={toolchain}/lib/swift/macosx");
    println!("cargo:rustc-link-lib=static=apple_translate");
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}
