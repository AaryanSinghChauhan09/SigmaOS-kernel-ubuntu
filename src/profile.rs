//! Ubuntu kernel meta-component profile.
//!
//! Models the Ubuntu-side kernel bring-up: apt package selection
//! (`linux-image-generic`, `linux-headers-generic`,
//! `linux-modules-extra`, `initramfs-tools`, `grub-*`), the
//! initramfs-tools `modules` file, kernel command-line
//! construction, and an ordered install plan. Mechanism layer only —
//! emits plans/commands, does not run apt or update-initramfs.

use serde::{Deserialize, Serialize};

/// Packages the Ubuntu kernel profile installs (ordered).
pub const UBUNTU_KERNEL_PACKAGES: &[&str] = &[
    "linux-image-generic",
    "linux-headers-generic",
    "linux-modules-extra-$(uname -r)",
    "initramfs-tools",
    "initramfs-tools-core",
    "grub-pc",
    "grub-efi-amd64",
    "linux-firmware",
];

/// Modules loaded into every Ubuntu initramfs via
/// `/etc/initramfs-tools/modules` (storage + crypto essentials;
/// Ubuntu's generic kernel has most drivers builtin).
pub const INITRAMFS_MODULES: &[&str] = &[
    "sd_mod",
    "sr_mod",
    "cdrom",
    "usb_storage",
    "uas",
    "nvme",
    "ahci",
    "mmc_block",
    "sdhci",
    "sdhci_pci",
    "loop",
    "dm_mod",
    "dm_snapshot",
    "overlay",
    "virtio_blk",
    "virtio_pci",
    "btrfs",
    "ext4",
    "xfs",
    "zstd",
];

/// Kernel command-line parameters for an Ubuntu install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelParams {
    /// Root device spec (`UUID=...`, `/dev/sda2`, `PARTUUID=...`).
    pub root: String,
    /// Read-only root (Ubuntu/Debian default; `rw` is the exception).
    pub rw: bool,
    /// Extra parameters appended verbatim.
    pub extra: Vec<String>,
}

impl KernelParams {
    /// Build the cmdline string.
    pub fn cmdline(&self) -> String {
        let mut parts = vec![format!("root={}", self.root)];
        parts.push(if self.rw {
            "rw".to_string()
        } else {
            "ro".to_string()
        });
        parts.extend(self.extra.iter().cloned());
        parts.join(" ")
    }
}

/// Ordered install-plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum InstallStep {
    /// `apt-get install -y <pkgs...>`
    AptInstall {
        /// Packages to install.
        packages: Vec<String>,
    },
    /// Write `/etc/initramfs-tools/modules`.
    WriteInitramfsModules {
        /// Module names, one per line.
        modules: Vec<String>,
    },
    /// `update-initramfs -u -k all`.
    UpdateInitramfs,
    /// `update-grub` (or kernelstub on Ubuntu Core).
    UpdateGrub,
    /// Bootloader entry cmdline hint.
    BootloaderEntry {
        /// Kernel command line for the boot entry.
        cmdline: String,
    },
}

/// Errors from profile validation.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    /// Root spec is empty.
    #[error("root device spec is empty")]
    EmptyRoot,
    /// Root spec contains whitespace.
    #[error("root device spec contains whitespace: {0}")]
    BadRoot(String),
    /// An extra cmdline param contains whitespace.
    #[error("extra param contains whitespace: {0}")]
    BadExtra(String),
}

/// Validate and build kernel params. Ubuntu defaults to `ro`.
pub fn kernel_params(
    root: &str,
    rw: bool,
    extra: Vec<String>,
) -> Result<KernelParams, ProfileError> {
    if root.trim().is_empty() {
        return Err(ProfileError::EmptyRoot);
    }
    if root.chars().any(char::is_whitespace) {
        return Err(ProfileError::BadRoot(root.to_string()));
    }
    for e in &extra {
        if e.chars().any(char::is_whitespace) {
            return Err(ProfileError::BadExtra(e.clone()));
        }
    }
    Ok(KernelParams {
        root: root.to_string(),
        rw,
        extra,
    })
}

/// Build the ordered install plan.
pub fn install_plan(params: &KernelParams, modules: &[String]) -> Vec<InstallStep> {
    vec![
        InstallStep::AptInstall {
            packages: UBUNTU_KERNEL_PACKAGES
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        InstallStep::WriteInitramfsModules {
            modules: modules.to_vec(),
        },
        InstallStep::UpdateInitramfs,
        InstallStep::UpdateGrub,
        InstallStep::BootloaderEntry {
            cmdline: params.cmdline(),
        },
    ]
}

/// Render `/etc/initramfs-tools/modules` text.
pub fn render_initramfs_modules(modules: &[String]) -> String {
    let mut out = String::from("# SigmaOS Ubuntu kernel profile — generated\n");
    for m in modules {
        out.push_str(m);
        out.push('\n');
    }
    out
}

/// Render the apt-get install command for a step.
pub fn render_apt_step(packages: &[String]) -> String {
    format!("apt-get install -y {}", packages.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_ro_default() {
        let p = kernel_params("UUID=abcd-1234", false, vec![]).unwrap();
        assert_eq!(p.cmdline(), "root=UUID=abcd-1234 ro");
        let p2 = kernel_params(
            "UUID=abcd-1234",
            true,
            vec!["quiet".into(), "splash".into()],
        )
        .unwrap();
        assert_eq!(p2.cmdline(), "root=UUID=abcd-1234 rw quiet splash");
    }

    #[test]
    fn param_validation() {
        assert!(matches!(
            kernel_params("", false, vec![]),
            Err(ProfileError::EmptyRoot)
        ));
        assert!(matches!(
            kernel_params("UUID=has space", false, vec![]),
            Err(ProfileError::BadRoot(_))
        ));
        assert!(matches!(
            kernel_params("UUID=x", false, vec!["bad param".into()]),
            Err(ProfileError::BadExtra(_))
        ));
    }

    #[test]
    fn install_plan_order() {
        let p = kernel_params("UUID=x", false, vec![]).unwrap();
        let plan = install_plan(&p, &["sd_mod".into()]);
        assert_eq!(plan.len(), 5);
        assert!(matches!(plan[0], InstallStep::AptInstall { .. }));
        assert!(matches!(plan[4], InstallStep::BootloaderEntry { .. }));
        if let InstallStep::BootloaderEntry { cmdline } = &plan[4] {
            assert_eq!(cmdline, "root=UUID=x ro");
        }
    }

    #[test]
    fn initramfs_modules_render() {
        let text = render_initramfs_modules(&["sd_mod".into(), "nvme".into()]);
        assert!(text.contains("sd_mod\nnvme\n"));
        assert!(text.starts_with('#'));
    }

    #[test]
    fn modules_cover_storage() {
        for m in [
            "sd_mod",
            "sr_mod",
            "usb_storage",
            "nvme",
            "ahci",
            "virtio_blk",
            "btrfs",
            "ext4",
        ] {
            assert!(INITRAMFS_MODULES.contains(&m), "missing {m}");
        }
    }

    #[test]
    fn packages_include_image_headers_initramfs() {
        for p in [
            "linux-image-generic",
            "linux-headers-generic",
            "initramfs-tools",
            "grub-pc",
            "linux-firmware",
        ] {
            assert!(UBUNTU_KERNEL_PACKAGES.contains(&p), "missing {p}");
        }
    }
}
