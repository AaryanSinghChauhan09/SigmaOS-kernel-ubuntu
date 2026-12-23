# SigmaOS-kernel-ubuntu

**Scaffold component** — a placeholder kernel-variant slot for
Ubuntu-compatible systems. The binary exposes a trivial `State`
machine (`start`/`stop`, `running` flag) plus a version print; it
does **not** build or boot a kernel.

The real kernel work lives in
[SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
(build) and
[SigmaOS-kernel-image](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-image)
(image assembly). This repo exists so distro-compat profiles can hang
off a named variant without touching the core kernel repos.

## Library

- `State { running }` — `new()`, `start()`, `stop()` (errors on
  double-start / stop-when-stopped)

## Build & Test

```sh
(no build recipe — see AGENTS.md)
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
