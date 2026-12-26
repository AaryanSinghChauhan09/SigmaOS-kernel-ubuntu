// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_help_version_params_and_failure_aaa() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-kernel-ubuntu");

    // Act
    let help = Command::new(bin).arg("--help").output().unwrap();
    let ver = Command::new(bin).arg("--version").output().unwrap();
    let params = Command::new(bin)
        .args(["params", "UUID=demo-1", "--extra", "quiet"])
        .output()
        .unwrap();
    let bad = Command::new(bin).args(["unknown-cmd"]).output().unwrap();

    // Assert
    assert!(help.status.success());
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("sigmaos-kernel-ubuntu"));
    assert!(params.status.success());
    assert_eq!(
        String::from_utf8_lossy(&params.stdout).trim(),
        "root=UUID=demo-1 ro quiet"
    );
    assert!(!bad.status.success());
}
