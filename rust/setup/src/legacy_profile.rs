//! A Rubylight host shares MintRemote's Apps key and service binary name, but not its settings.

use anyhow::{Context, Result, bail};
use std::{fs, io::ErrorKind, os::windows::fs::MetadataExt, path::Path};

// The USB/IP script shipped in MintRemote 8.1.6 wrote its install log to
// Butterpollo/config/logs, even on a fresh machine. It created the folder
// without writing a file when reusing an existing USB/IP installation.
// Recognise only that layout alongside an actual MintRemote configuration.
// Do not read, move or remove any of the files.
fn only_mint_driver_logs(program_data: &Path, old: &Path) -> Result<bool> {
    let mut mint = program_data.to_owned();
    for name in ["MintRemote", "config", "sunshine.conf"] {
        mint.push(name);
        let info = match fs::symlink_metadata(&mint) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
            result => result.with_context(|| format!("Cannot check {}", mint.display()))?,
        };
        if info.file_attributes() & 0x400 != 0
            || if name == "sunshine.conf" {
                !info.is_file()
            } else {
                !info.is_dir()
            }
        {
            return Ok(false);
        }
    }
    let mut entries = fs::read_dir(old)?;
    let Some(logs) = entries.next().transpose()? else {
        return Ok(false);
    };
    if logs.file_name() != "logs" || entries.next().transpose()?.is_some() {
        return Ok(false);
    }
    let info = logs.metadata()?;
    if !info.is_dir() || info.file_attributes() & 0x400 != 0 {
        return Ok(false);
    }
    for entry in fs::read_dir(logs.path())? {
        let entry = entry?;
        let info = entry.metadata()?;
        if !info.is_file() || info.file_attributes() & 0x400 != 0 {
            return Ok(false);
        }
        let name = entry.file_name();
        let Some((pid, guid)) = name
            .to_str()
            .and_then(|s| s.strip_prefix("MintRemote-usbip-install-"))
            .and_then(|s| s.strip_suffix(".log"))
            .and_then(|s| s.split_once('-'))
        else {
            return Ok(false);
        };
        if !pid
            .parse::<u32>()
            .is_ok_and(|id| id > 0 && id.to_string() == pid)
            || guid.len() != 32
            || !guid.bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// No profile import exists for the old Rust host. Never follow a junction, read a key,
/// or let a failed inspection turn an upgrade into a fresh installation.
pub(super) fn check(program_data: &Path) -> Result<()> {
    let mut path = program_data.to_owned();
    for name in ["Butterpollo", "config"] {
        path.push(name);
        let metadata = match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            result => result.with_context(|| format!("Cannot check {}", path.display()))?,
        };
        if !metadata.is_dir() || metadata.file_attributes() & 0x400 != 0 {
            bail!(
                "Cannot check the Rubylight profile safely at {}",
                path.display()
            );
        }
    }
    if only_mint_driver_logs(program_data, &path)? {
        return Ok(());
    }
    bail!(
        "Rubylight settings found in {}. MintRemote cannot migrate this profile yet. Keep the existing installation and its settings until a migration is available.",
        path.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_pc_and_mintremote_itself_can_install() -> Result<()> {
        let data = tempfile::tempdir()?;
        check(data.path())?;
        fs::create_dir_all(data.path().join("MintRemote/config"))?;
        fs::create_dir(data.path().join("Butterpollo"))?;
        check(data.path())?;
        Ok(())
    }

    #[test]
    fn mint_usb_logs_from_the_previous_setup_are_not_a_second_host() -> Result<()> {
        let data = tempfile::tempdir()?;
        let root = data.path();
        let old = root.join("Butterpollo/config");
        let logs = old.join("logs");
        fs::create_dir_all(&logs)?;
        let log = logs.join("MintRemote-usbip-install-1264-bf1bf36828c540d593005652cb4e0a37.log");
        fs::write(&log, "original")?;
        assert!(check(root).is_err());
        let mint = root.join("MintRemote/config");
        fs::create_dir_all(&mint)?;
        fs::write(mint.join("sunshine.conf"), "host")?;
        check(root)?;
        fs::write(logs.join("MintRemote-usbip-install-unexpected.log"), "")?;
        assert!(check(root).is_err());
        fs::remove_file(logs.join("MintRemote-usbip-install-unexpected.log"))?;
        fs::write(old.join("sunshine.conf"), "keep")?;
        assert!(check(root).is_err());
        assert_eq!(fs::read_to_string(&log)?, "original");
        assert_eq!(fs::read_to_string(old.join("sunshine.conf"))?, "keep");
        Ok(())
    }

    #[test]
    fn driver_reuse_can_leave_an_empty_logs_folder_but_not_other_entries() -> Result<()> {
        let data = tempfile::tempdir()?;
        let root = data.path();
        let mint = root.join("MintRemote/config");
        fs::create_dir_all(&mint)?;
        fs::write(mint.join("sunshine.conf"), "host")?;
        let old = root.join("Butterpollo/config");
        fs::create_dir_all(&old)?;
        assert!(check(root).is_err());
        let logs = old.join("logs");
        fs::create_dir(&logs)?;
        check(root)?;
        fs::create_dir(
            logs.join("MintRemote-usbip-install-1-00000000000000000000000000000000.log"),
        )?;
        assert!(check(root).is_err());
        Ok(())
    }

    #[test]
    fn legacy_settings_stop_an_upgrade_even_if_both_profiles_exist() -> Result<()> {
        let data = tempfile::tempdir()?;
        let old = data.path().join("Butterpollo/config");
        fs::create_dir_all(&old)?;
        fs::write(old.join("sunshine.conf"), "unchanged")?;
        let new = data.path().join("MintRemote/config");
        let error = check(data.path()).unwrap_err().to_string();
        assert!(error.contains("Rubylight") && error.contains("Butterpollo"));
        assert!(!new.exists());
        fs::create_dir_all(&new)?;
        assert!(check(data.path()).is_err());
        assert_eq!(fs::read_to_string(old.join("sunshine.conf"))?, "unchanged");
        assert_eq!(fs::read_dir(new)?.count(), 0);
        Ok(())
    }

    #[test]
    fn an_unexpected_root_is_not_a_missing_profile() -> Result<()> {
        let data = tempfile::tempdir()?;
        fs::write(data.path().join("Butterpollo"), "unexpected")?;
        assert!(check(data.path()).is_err());
        Ok(())
    }

    #[test]
    fn installers_check_again_under_the_lock_before_touching_the_host() {
        let main = include_str!("main.rs").split("fn main() {").nth(1).unwrap();
        let (before, under) = main.split_once("let _setup_lock = match lock").unwrap();
        assert!(before.contains("legacy_profile::check(&system::program_data())"));
        assert!(before.find("check_profile();").unwrap() < before.find("gpu::refusal").unwrap());
        assert!(
            under.find("check_profile();").unwrap()
                < under.find("system::sweep_stale_setup_tasks()").unwrap()
        );
    }
}
