# SigmaOS-kernel-ubuntu

Ubuntu kernel meta-component — apt package plan, initramfs-tools
modules, kernel command line. Ubuntu member of the
`SigmaOS-kernel-<distro>` variant family (first real implementations:
this repo and `SigmaOS-kernel-arch`).

- **Category:** sigmaos / kernel
- **Engine:** kernel-ubuntu
- **Language:** Rust
- **Provides:** kernel, ubuntu-kernel-profile, initramfs-plan, kernel-cmdline

## What it does

- **`UBUNTU_KERNEL_PACKAGES`** — ordered `apt-get install` set:
  `linux-image-generic linux-headers-generic linux-modules-extra
  initramfs-tools initramfs-tools-core grub-pc grub-efi-amd64
  linux-firmware`.
- **`INITRAMFS_MODULES`** — `/etc/initramfs-tools/modules` entries
  (storage + crypto essentials: sd_mod/sr_mod/usb_storage/uas/nvme/
  ahci/mmc/virtio/btrfs/ext4/xfs/zstd…).
- **`KernelParams`** — root spec + **`ro` default** (Ubuntu/Debian
  convention, unlike Arch's `rw`) + extra `K=V`; whitespace rejected.
- **`install_plan`** — ordered `InstallStep`s: apt install →
  initramfs modules write → `update-initramfs -u -k all` →
  `update-grub` (kernelstub noted for Ubuntu Core) → bootloader
  cmdline.
- **`render_initramfs_modules`/`render_apt_step`** — command/file text.

## CLI

```sh
sigmaos-kernel-ubuntu params 'UUID=1234-ABCD' --extra quiet --extra splash
sigmaos-kernel-ubuntu plan 'UUID=x' --rw
sigmaos-kernel-ubuntu modules|conf|packages|demo
```

## Honest limits

Plan/config *generation* only — does not run apt, update-initramfs,
or update-grub. Replaces the previous placeholder `State` machine
with a real tested implementation.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
