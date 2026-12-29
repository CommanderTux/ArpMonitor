use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=NPCAP_SDK_DIR");
    println!("cargo:rerun-if-env-changed=LIBPCAP_LIBDIR");
    if env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows") {
        return;
    }

    let sdk = env::var_os("NPCAP_SDK_DIR").map(PathBuf::from).unwrap_or_else(|| {
        panic!(
            "Npcap SDK is required to link the Windows build. Download and extract the SDK, then set NPCAP_SDK_DIR to its root folder."
        )
    });
    let architecture = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "ARM64",
        Ok("x86") => "",
        _ => panic!("Unsupported Windows architecture for the Npcap SDK"),
    };
    let arch_lib = sdk.join("Lib").join(architecture);
    let base_lib = sdk.join("Lib");
    let library_directory = if arch_lib.join("wpcap.lib").is_file() {
        arch_lib
    } else if base_lib.join("wpcap.lib").is_file() {
        base_lib
    } else {
        panic!(
            "Could not find wpcap.lib under {}. Set NPCAP_SDK_DIR to the extracted Npcap SDK folder for this target architecture.",
            sdk.display()
        );
    };
    println!("cargo:rustc-link-search=native={}", library_directory.display());
    println!("cargo:rustc-link-lib=delayimp");
    println!("cargo:rustc-link-arg-bin=ArpMonitor=/DELAYLOAD:wpcap.dll");

    let manifest_directory = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let icon_path = manifest_directory.join("..").join("app.ico");
    println!("cargo:rerun-if-changed={}", icon_path.display());
    if !icon_path.is_file() {
        panic!("Could not find the ArpMonitor icon at {}", icon_path.display());
    }
    let mut resource = winres::WindowsResource::new();
    resource
        .set_icon(icon_path.to_str().expect("icon path must be valid Unicode"))
        .set("FileDescription", "ArpMonitor")
        .set("ProductName", "ArpMonitor");
    resource
        .compile()
        .unwrap_or_else(|error| panic!("Could not embed the ArpMonitor Windows icon: {error}"));
}
