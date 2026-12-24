// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Install-context helpers retained after removing the built-in updater.
//!
//! The in-app update check, download, signature verification and restart flow were removed.
//! What remains is only the read-only detection of how this copy was installed (setup vs.
//! package manager), which the tray, uninstall page and startup path still consult.

use std::path::{Path, PathBuf};

pub(crate) const SETUP_UNINSTALLER: &str = "unins000.exe";

/// Whether the installer put the running exe where it is (its uninstaller sits next to it).
pub(crate) fn installed_by_setup() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| std::env::current_exe().is_ok_and(|exe| setup_install_at(&exe)))
}

/// Whether `exe` is an installed copy: Inno Setup's `unins000.exe` is in the same folder.
pub(crate) fn setup_install_at(exe: &Path) -> bool {
    exe.parent()
        .is_some_and(|dir| dir.join(SETUP_UNINSTALLER).is_file())
}

/// Package manager that installed this copy. It owns the exe, so Arke must not replace it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PackageManager {
    Scoop,
    Winget,
    /// A `.deb` (Debian, Ubuntu)
    Apt,
    /// An `.rpm` on Fedora, AlmaLinux and their kin
    Dnf,
    /// An `.rpm` on openSUSE
    Zypper,
    /// An Arch Linux package (`.pkg.tar.zst`, or the AUR's `arke-bin`)
    Pacman,
    /// A Nix package in a user's profile (`nix profile`, NixOS or Nix elsewhere): its program is
    /// in the read-only Nix store
    Nix,
    /// A Nix package of NixOS's system configuration
    NixOs,
    /// The AUR's `arke-bin`, which an AUR helper updates
    Aur,
}

impl PackageManager {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Scoop => "Scoop",
            Self::Winget => "winget",
            Self::Apt => "APT",
            Self::Dnf => "DNF",
            Self::Zypper => "zypper",
            Self::Pacman => "pacman",
            Self::Nix => "Nix",
            Self::NixOs => "NixOS",
            Self::Aur => "AUR",
        }
    }

    /// Command that removes Arke through this package manager.
    #[cfg_attr(
        not(windows),
        expect(dead_code, reason = "only Windows' uninstall page shows it")
    )]
    pub(crate) const fn uninstall_command(self) -> &'static str {
        match self {
            Self::Scoop => "scoop uninstall arke",
            Self::Winget => "winget uninstall Koimsurai.Arke",
            Self::Apt => "sudo apt remove arke",
            Self::Dnf => "sudo dnf remove arke",
            Self::Zypper => "sudo zypper remove arke",
            Self::Pacman => "sudo pacman -R arke",
            Self::Nix => "nix profile remove arke",
            Self::NixOs => "sudo nixos-rebuild switch",
            Self::Aur => "sudo pacman -R arke-bin",
        }
    }
}

/// Whether a package manager owns the running exe: on Windows Scoop or winget, judged by where it
/// lives; elsewhere a distribution package ([`packaged_by`]). Cached; the first call reads a file,
/// so `app_main` makes it before the UI thread needs the answer.
pub(crate) fn package_manager() -> Option<PackageManager> {
    static FOUND: std::sync::OnceLock<Option<PackageManager>> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        if !cfg!(windows) {
            let found = packaged_by(&exe, PACKAGED_BY, Path::new("/usr/bin/zypper").exists());
            if found == Some(PackageManager::Nix) {
                let home = std::env::var_os("HOME").map(PathBuf::from);
                return Some(nix_install(
                    &exe,
                    Path::new("/etc/NIXOS").exists(),
                    &nix_profiles(home.as_deref()),
                ));
            }
            return found;
        }
        let scoop_roots = ["SCOOP", "SCOOP_GLOBAL"]
            .iter()
            .filter_map(|var| std::env::var_os(var).map(PathBuf::from))
            .collect::<Vec<_>>();
        package_manager_for(&exe, &scoop_roots)
    })
}

/// The user's Nix profiles under `home`, where `nix profile` (and `nix-env`) install.
fn nix_profiles(home: Option<&Path>) -> Vec<PathBuf> {
    let Some(home) = home else {
        return Vec::new();
    };
    vec![
        home.join(".nix-profile"),
        home.join(".local/state/nix/profile"),
    ]
}

/// Who updates an Arke from the Nix store: NixOS's configuration, unless the program is the one
/// a user's profile (`profiles`) runs, or the system isn't NixOS (`nixos`).
fn nix_install(exe: &Path, nixos: bool, profiles: &[PathBuf]) -> PackageManager {
    let exe = std::fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    let in_profile = profiles.iter().any(|profile| {
        std::fs::canonicalize(profile.join("bin/arke")).is_ok_and(|program| program == exe)
    });
    if nixos && !in_profile {
        PackageManager::NixOs
    } else {
        PackageManager::Nix
    }
}

/// Set when Arke is compiled for a distribution's own package (`ARKE_PACKAGED_BY=rpm cargo build
/// ...`): its updates come from that package manager, never from Arke. The packages Arke's
/// releases have carry the same program as the tarball and say so with [`PACKAGED_BY_FILE`]
/// instead. One of the words [`package_manager_named`] reads.
const PACKAGED_BY: Option<&str> = option_env!("ARKE_PACKAGED_BY");

/// The file a package puts next to its program's `share` folder to name its kind
/// (`/usr/share/arke/packaged-by` for `/usr/bin/arke`; `packaging/linux/nfpm.yaml` writes it).
/// A tarball install has none and updates itself.
const PACKAGED_BY_FILE: &str = "share/arke/packaged-by";

/// The package manager for `exe` on Linux: the one Arke was compiled for (`built`), else the one
/// named in the [`PACKAGED_BY_FILE`] of its prefix. `zypper` tells openSUSE's `.rpm` from
/// Fedora's.
fn packaged_by(exe: &Path, built: Option<&str>, zypper: bool) -> Option<PackageManager> {
    if let Some(word) = built {
        return package_manager_named(word, zypper);
    }
    // Nothing in the Nix store can be replaced, whoever packaged it and whatever it says.
    if exe.starts_with("/nix/store") {
        return Some(PackageManager::Nix);
    }
    let prefix = exe.parent()?.parent()?;
    let word = std::fs::read_to_string(prefix.join(PACKAGED_BY_FILE)).ok()?;
    package_manager_named(&word, zypper)
}

/// The package manager a package kind (`deb`, `rpm`, `archlinux`, as nFPM names them) or a tool
/// (`apt`, `dnf`, `zypper`, `pacman`) stands for.
fn package_manager_named(word: &str, zypper: bool) -> Option<PackageManager> {
    match word.trim() {
        "deb" | "apt" => Some(PackageManager::Apt),
        "rpm" if zypper => Some(PackageManager::Zypper),
        "rpm" | "dnf" => Some(PackageManager::Dnf),
        "zypper" => Some(PackageManager::Zypper),
        "archlinux" | "pacman" => Some(PackageManager::Pacman),
        "aur" => Some(PackageManager::Aur),
        "nix" => Some(PackageManager::Nix),
        _ => None,
    }
}

/// `scoop_roots`: custom Scoop install folders from the SCOOP / SCOOP_GLOBAL variables.
pub(crate) fn package_manager_for(exe: &Path, scoop_roots: &[PathBuf]) -> Option<PackageManager> {
    let path = exe.to_string_lossy().to_lowercase().replace('/', "\\");
    let in_custom_scoop = scoop_roots.iter().any(|root| {
        let root = root.to_string_lossy().to_lowercase().replace('/', "\\");
        let root = root.trim_end_matches('\\');
        !root.is_empty() && path.starts_with(&format!("{root}\\apps\\"))
    });
    if in_custom_scoop || path.contains("\\scoop\\apps\\") {
        Some(PackageManager::Scoop)
    } else if path.contains("\\microsoft\\winget\\packages\\")
        || path.contains("\\microsoft\\winget\\links\\")
    {
        Some(PackageManager::Winget)
    } else {
        None
    }
}

