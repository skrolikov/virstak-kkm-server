use libloading::os::windows::{Library, LOAD_WITH_ALTERED_SEARCH_PATH};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use winreg::enums::*;
use winreg::RegKey;

const DLL_NAME: &str = "fptr10.dll";

fn add_install_dir(paths: &mut Vec<PathBuf>, dir: &Path) {
    for suffix in [
        DLL_NAME,
        r"bin\fptr10.dll",
        r"KKT\bin\fptr10.dll",
        r"Drivers10\KKT\bin\fptr10.dll",
    ] {
        let path = dir.join(suffix);
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
}

fn library_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    // Services do not inherit a user's PATH. Support a machine-level override.
    if let Some(path) = std::env::var_os("ATOL_DRIVER_PATH").filter(|v| !v.is_empty()) {
        let path = PathBuf::from(path);
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("dll"))
        {
            paths.push(path);
        } else {
            add_install_dir(&mut paths, &path);
        }
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
        if let Ok(key) =
            hklm.open_subkey_with_flags(r"SOFTWARE\ATOL\Drivers\10.0\KKT", KEY_READ | view)
        {
            if let Ok(dir) = key.get_value::<String, _>("INSTALL_DIR") {
                add_install_dir(&mut paths, Path::new(&dir));
            }
        }
    }
    for variable in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(dir) = std::env::var_os(variable).filter(|v| !v.is_empty()) {
            add_install_dir(&mut paths, &PathBuf::from(dir).join(r"ATOL\Drivers10\KKT"));
        }
    }
    // Also cover installations whose service environment lacks these variables.
    for dir in [
        r"C:\Program Files\ATOL\Drivers10\KKT",
        r"C:\Program Files (x86)\ATOL\Drivers10\KKT",
    ] {
        add_install_dir(&mut paths, Path::new(dir));
    }
    paths
}

fn check_architecture(path: &Path) -> Result<(), String> {
    let read_machine = || -> std::io::Result<u16> {
        let mut file = std::fs::File::open(path)?;
        let mut header = [0u8; 64];
        file.read_exact(&mut header)?;
        if &header[..2] != b"MZ" {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid DOS header",
            ));
        }
        let offset = u32::from_le_bytes(header[60..64].try_into().unwrap());
        file.seek(SeekFrom::Start(offset as u64))?;
        let mut pe = [0u8; 6];
        file.read_exact(&mut pe)?;
        if &pe[..4] != b"PE\0\0" {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid PE header",
            ));
        }
        Ok(u16::from_le_bytes([pe[4], pe[5]]))
    };
    let machine = read_machine().map_err(|err| format!("Cannot read DLL architecture: {err}"))?;
    let expected = if cfg!(target_arch = "x86_64") {
        0x8664
    } else {
        0x014c
    };
    if machine != expected {
        let architecture = match machine {
            0x014c => "32-bit (x86)",
            0x8664 => "64-bit (x64)",
            _ => "unsupported architecture",
        };
        return Err(format!(
            "DLL is {architecture}, but KKM Server is {}-bit. Install the matching ATOL DTO10 driver; the folder name does not determine DLL architecture",
            usize::BITS
        ));
    }
    Ok(())
}

pub(super) fn load() -> Result<libloading::Library, String> {
    load_candidates(&library_candidates())
}

fn load_candidates(paths: &[PathBuf]) -> Result<libloading::Library, String> {
    let mut errors = Vec::new();
    for path in paths.iter().filter(|path| path.is_file()) {
        if let Err(err) = check_architecture(path) {
            errors.push(format!("{}: {err}", path.display()));
            continue;
        }
        let path = match path.canonicalize() {
            Ok(path) => path,
            Err(err) => {
                errors.push(format!("{}: {err}", path.display()));
                continue;
            }
        };
        // Absolute path + altered search path resolves DTO10's sibling DLLs,
        // even when the Windows service's current directory is System32.
        match unsafe { Library::load_with_flags(&path, LOAD_WITH_ALTERED_SEARCH_PATH) } {
            Ok(library) => {
                tracing::info!("Loaded ATOL driver from {}", path.display());
                return Ok(library.into());
            }
            Err(err) => errors.push(format!(
                "{}: {err}. Check that all ATOL DTO10 dependency DLLs are installed",
                path.display()
            )),
        }
    }
    if errors.is_empty() {
        Err(format!(
            "fptr10.dll not found. Install ATOL DTO10 ({}-bit) or set the machine environment variable ATOL_DRIVER_PATH to its bin directory. Searched: {}",
            usize::BITS,
            paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("; ")
        ))
    } else {
        Err(format!(
            "ATOL driver found but could not be loaded: {}",
            errors.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_x86_program_files_and_registry_install_roots() {
        let root = Path::new(r"C:\Program Files (x86)\ATOL\Drivers10\KKT");
        let mut paths = Vec::new();
        add_install_dir(&mut paths, root);
        add_install_dir(&mut paths, root);
        assert_eq!(paths.len(), 4);
        assert!(paths.contains(&root.join(r"bin\fptr10.dll")));
        let mut bin_paths = Vec::new();
        add_install_dir(&mut bin_paths, &root.join("bin"));
        assert!(bin_paths.contains(&root.join(r"bin\fptr10.dll")));
        assert!(library_candidates().contains(&root.join(r"bin\fptr10.dll")));
    }

    #[test]
    fn reports_missing_driver_with_searched_path() {
        let missing = std::env::temp_dir()
            .join(uuid::Uuid::new_v4().to_string())
            .join(DLL_NAME);
        let error = load_candidates(&[missing.clone()]).err().unwrap();
        assert!(error.contains("not found"));
        assert!(error.contains(&missing.display().to_string()));
    }

    #[test]
    fn reports_wrong_bitness_and_continues_to_other_candidates() {
        let dir = std::env::temp_dir().join(format!("kkm-atol-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let wrong = dir.join(DLL_NAME);
        let invalid = dir.join("invalid.dll");
        let mut pe = [0u8; 70];
        pe[..2].copy_from_slice(b"MZ");
        pe[60..64].copy_from_slice(&64u32.to_le_bytes());
        pe[64..68].copy_from_slice(b"PE\0\0");
        let machine: u16 = if cfg!(target_arch = "x86_64") {
            0x014c
        } else {
            0x8664
        };
        pe[68..70].copy_from_slice(&machine.to_le_bytes());
        std::fs::write(&wrong, pe).unwrap();
        std::fs::write(&invalid, b"invalid DLL").unwrap();
        let error = load_candidates(&[wrong.clone(), invalid.clone()])
            .err()
            .unwrap();
        // An incompatible installation must not prevent loading a matching DLL.
        let system_dll =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\version.dll");
        let loaded = load_candidates(&[wrong.clone(), system_dll]);
        std::fs::remove_file(&wrong).unwrap();
        std::fs::remove_file(&invalid).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        assert!(error.contains("driver found but could not be loaded"));
        assert!(error.contains("Install the matching ATOL DTO10 driver"));
        assert!(error.contains(&invalid.display().to_string()));
        assert!(!error.contains("not found"));
        assert!(loaded.is_ok(), "{}", loaded.err().unwrap());
    }
}
