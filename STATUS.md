# SigmaOS-kernel-ubuntu — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-kernel-ubuntu` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Ubuntu kernel meta-component for SigmaOS fallback compatibility.
- **Working State:** **Implemented (Tests Passing)**
- **Component Metadata:** Name `sigmaos-kernel-ubuntu` · Version `6.8.0-generic` · Kind `kernel` · Category `sigmaos`
- **Declared Maturity:** `Stable` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 6 tests green; CLI e2e verified (params/plan/modules/conf/packages/demo); cargo clippy -D warnings clean
- **Next Milestone:** kernel flavor variants (hwe/lowlatency), dracut backend, kernelstub option, live patching
- **Primary Language & Build:** `Rust` (Cargo.toml + src/)
- **Codebase Footprint:** Rust lib+bin, profile.rs + 6 unit tests
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-ubuntu.git` · Last Commit: `dd829d0 (2026-12-07) Harden CI: least-privilege permissions, concurrency, job timeout` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** kernel
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Run `bash -n` on every shell script and enforce `set -euo pipefail`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Bootloader, Kernel & Hardware Abstraction)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** systemd-boot & GRUB2 (boot slot & loader contracts); RAUC & Mender (atomic A/B rootfs & rollback counters); Redox OS & TockOS (safe-Rust OS/driver isolation).

- Enforce atomic state transitions (write-temp + fsync + rename) for boot slot metadata, BCD/BLS entries, and rollback counters.
- Never panic or unwrap on hardware/firmware/ACPI/PCI probe inputs; return explicit typed errors and degrade gracefully.
- Keep `#![forbid(unsafe_code)]` wherever possible; if hardware MMIO/FFI is ever required in isolated crates, document safety invariants.
- Include deterministic failure-path tests simulating power loss, corrupted slot headers, and automatic rollback.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Add AAA + FIRST unit and failure-path tests so working state advances to `Implemented & Tested`.
- [ ] Deliver declared next milestone: Integration with system profile.

### 4.2 Architecture & Feature Roadmap (Bootloader, Kernel & Hardware Abstraction)

1. Harden atomic boot-slot/state persistence with fsync barriers, checksummed headers, and deterministic rollback counters (RAUC/systemd-boot pattern).
2. Add QEMU/OVMF hardware-in-the-loop and fault-injection tests covering corrupted metadata and partial-write recovery.
3. Integrate cleanly with `SigmaOS-system` and `SigmaOS-ISO` boot profiles for end-to-end verified boot.

### Debian-Track Readiness (Debian/Mint-style stability)

Ubuntu is Debian-derived; the trixie edition's kernel strategy
(`linux-image` packages via apt, `trixie-sigmaos` suite) should reuse
this component's meta-package layout where compatible. Keep kernel
ABI/config assumptions documented per track.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Next milestone:** Integration with system profile
- **Test evidence:** Component builds and functions correctly
- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
