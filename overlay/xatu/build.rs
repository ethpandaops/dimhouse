use std::env;
use std::fs;
use std::io::Read;
use std::path::Path;

// Version of xatu-sidecar to download from GitHub releases
// Update this when new versions are released: https://github.com/ethpandaops/xatu-sidecar/releases
const XATU_SIDECAR_VERSION: &str = "v0.1.5";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let lib_dir = Path::new(&manifest_dir).join("src");

    // Some lighthouse branches make the signed bid a fork superstruct, and some of those its message too.
    println!("cargo:rustc-check-cfg=cfg(xatu_signed_bid_superstruct)");
    println!("cargo:rustc-check-cfg=cfg(xatu_bid_superstruct)");
    let execution_types = Path::new(&manifest_dir).join("../consensus/types/src/execution");
    let is_superstruct = |file: &str| {
        fs::read_to_string(execution_types.join(file)).is_ok_and(|src| src.contains("#[superstruct("))
    };
    if is_superstruct("signed_execution_payload_bid.rs") {
        if is_superstruct("execution_payload_bid.rs") {
            println!("cargo:rustc-cfg=xatu_bid_superstruct");
        } else {
            println!("cargo:rustc-cfg=xatu_signed_bid_superstruct");
        }
    }

    // Heze lighthouse makes ExecutionPayloadEnvelope a fork superstruct read through getters.
    println!("cargo:rustc-check-cfg=cfg(xatu_envelope_superstruct)");
    let envelope_src = Path::new(&manifest_dir)
        .join("../consensus/types/src/execution/execution_payload_envelope.rs");
    if fs::read_to_string(&envelope_src).is_ok_and(|src| src.contains("ExecutionPayloadEnvelopeRef")) {
        println!("cargo:rustc-cfg=xatu_envelope_superstruct");
    }

    // Later Heze lighthouse also makes SignedExecutionPayloadEnvelope a superstruct, with `message()`.
    println!("cargo:rustc-check-cfg=cfg(xatu_signed_envelope_superstruct)");
    let signed_envelope_src = Path::new(&manifest_dir)
        .join("../consensus/types/src/execution/signed_execution_payload_envelope.rs");
    if fs::read_to_string(&signed_envelope_src)
        .is_ok_and(|src| src.contains("SignedExecutionPayloadEnvelopeGloas"))
    {
        println!("cargo:rustc-cfg=xatu_signed_envelope_superstruct");
    }

    // Partial data column capture needs the fork-aware partial types (release-v8.3.0 onwards).
    println!("cargo:rustc-check-cfg=cfg(xatu_partial_columns)");
    let partial_src = Path::new(&manifest_dir)
        .join("../consensus/types/src/data/partial_data_column_sidecar.rs");
    if fs::read_to_string(&partial_src).is_ok_and(|src| src.contains("PartialDataColumnGroupId")) {
        println!("cargo:rustc-cfg=xatu_partial_columns");
    }

    // PQ lighthouse turns the gossip message types into fork superstructs with XMSS signature variants.
    println!("cargo:rustc-check-cfg=cfg(xatu_pq)");
    let attestation_src =
        Path::new(&manifest_dir).join("../consensus/types/src/attestation/attestation.rs");
    let attestation_src = fs::read_to_string(&attestation_src).unwrap_or_default();
    if attestation_src.contains("SingleAttestationPq") {
        println!("cargo:rustc-cfg=xatu_pq");
    }

    // Izar lighthouse keeps the gossip message types and adds separate XMSS-signed `*Izar` types.
    println!("cargo:rustc-check-cfg=cfg(xatu_izar_gossip_types)");
    if attestation_src.contains("pub struct SingleAttestationIzar") {
        println!("cargo:rustc-cfg=xatu_izar_gossip_types");
    }

    // Use platform-appropriate library extension
    let lib_ext = if cfg!(target_os = "macos") {
        "dylib"
    } else {
        "so"
    };
    let lib_filename = format!("libxatu.{}", lib_ext);
    let lib_path = lib_dir.join(&lib_filename);

    // Check if we need to download the library
    if !lib_path.exists() || should_update_library(&lib_path) {
        download_xatu_sidecar(&lib_dir)?;
    }

    // Tell cargo where to find the library
    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=dylib=xatu");

    // Copy the library to the output directory
    let out_dir = env::var("OUT_DIR").unwrap();
    let profile = env::var("PROFILE").unwrap();
    let target_dir = Path::new(&out_dir)
        .ancestors()
        .find(|p| p.ends_with(&profile))
        .unwrap()
        .parent()
        .unwrap();

    let lib_file = lib_dir.join(&lib_filename);
    let dest_file = target_dir.join(&profile).join(&lib_filename);

    if lib_file.exists() {
        std::fs::copy(&lib_file, &dest_file).expect("Failed to copy libxatu to output directory");

        // On macOS, fix the library install name to use @rpath for proper dynamic loading
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            let status = Command::new("install_name_tool")
                .args(["-id", "@rpath/libxatu.dylib", dest_file.to_str().unwrap()])
                .status()
                .expect("Failed to run install_name_tool");
            if !status.success() {
                panic!("install_name_tool failed to set install name");
            }
        }
    }

    // Set rpath to look in the same directory as the binary
    // These need to be passed to the final binary, not just this crate
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-arg=-Wl,-rpath,@loader_path");
        println!("cargo:rustc-link-arg=-Wl,-rpath,@loader_path/../lib");
    }
    #[cfg(not(target_os = "macos"))]
    {
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/../lib");
        println!("cargo:rustc-link-arg=-Wl,--enable-new-dtags");
    }

    Ok(())
}

fn should_update_library(_lib_path: &Path) -> bool {
    // For now, always use the existing library if it exists
    // In the future, we could check if a newer version is available
    false
}

fn download_xatu_sidecar(lib_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let platform = match (env::consts::OS, env::consts::ARCH) {
        ("linux", "x86_64") => "linux_amd64",
        ("linux", "aarch64") => "linux_arm64",
        ("macos", "x86_64") => "darwin_amd64",
        ("macos", "aarch64") => "darwin_arm64",
        _ => {
            return Err(format!(
                "Unsupported platform: {} {}",
                env::consts::OS,
                env::consts::ARCH
            )
            .into())
        }
    };

    let lib_name = if env::consts::OS == "macos" {
        "libxatu.dylib"
    } else {
        "libxatu.so"
    };

    let url = format!(
        "https://github.com/ethpandaops/xatu-sidecar/releases/download/{}/xatu-sidecar_{}_{}.tar.gz",
        XATU_SIDECAR_VERSION,
        XATU_SIDECAR_VERSION.trim_start_matches('v'), // Remove 'v' prefix for filename
        platform
    );

    println!(
        "cargo:warning=Downloading xatu-sidecar {} for {}",
        XATU_SIDECAR_VERSION, platform
    );

    // Download the tarball
    let response = ureq::get(&url).call()?;
    let mut data = Vec::new();
    response.into_reader().read_to_end(&mut data)?;

    // Extract the library
    let tar = flate2::read::GzDecoder::new(&data[..]);
    let mut archive = tar::Archive::new(tar);

    // Determine output filename based on platform
    let output_lib_name = if env::consts::OS == "macos" {
        "libxatu.dylib"
    } else {
        "libxatu.so"
    };

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?;
        if path.file_name() == Some(std::ffi::OsStr::new(lib_name)) {
            let dest_path = lib_dir.join(output_lib_name);
            let mut dest_file = fs::File::create(&dest_path)?;
            std::io::copy(&mut entry, &mut dest_file)?;

            // Make the library executable
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&dest_path)?.permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&dest_path, perms)?;
            }

            // On macOS, fix the library install name to use @rpath for proper dynamic loading
            #[cfg(target_os = "macos")]
            {
                use std::process::Command;
                let status = Command::new("install_name_tool")
                    .args(["-id", "@rpath/libxatu.dylib", dest_path.to_str().unwrap()])
                    .status()?;
                if !status.success() {
                    return Err("install_name_tool failed to set install name".into());
                }
            }

            println!("cargo:warning=Successfully downloaded xatu-sidecar library");
            return Ok(());
        }
    }

    Err(format!("Library {} not found in release archive", lib_name).into())
}
