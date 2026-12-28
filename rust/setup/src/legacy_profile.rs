//! A Rubylight host shares MintRemote's Apps key and service binary name, but not its settings.

use anyhow::{Context, Result, bail};
use std::{fs, io::ErrorKind, os::windows::fs::MetadataExt, path::Path};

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
