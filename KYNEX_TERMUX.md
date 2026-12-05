# Kynex / kcode — Termux ARM32

Kynex is the working project identity for this fork. The intended interactive command is `kcode`.

## Device target

The first mobile target is Android ARMv7 (`armv7-linux-androideabi`), matching 32-bit Termux installations such as `process.arch=arm` / `armeabi-v7a`. This is different from ARM64 (`aarch64-linux-android`).

Rust supports cross-compiling Android ARMv7 binaries with the Android NDK. The project also uses AWS-LC through rustls; AWS-LC lists Android ARMv7 as a build-supported platform. These facts make an ARM32 build technically plausible, but do not prove that the complete Kynex/Jcode dependency graph or runtime is already compatible.

## Build status

The workflow at `.github/workflows/termux-arm32.yml` is an initial cross-build gate. It:

1. Installs the Rust ARMv7 Android target and Android NDK.
2. Builds the existing CLI with default optional features disabled.
3. Verifies that the output is a 32-bit ARM ELF.
4. Publishes the binary as the Actions artifact `kynex-kcode-termux-arm32`.

**A successful compile is not the same as a successful run in Termux.** Runtime validation on a real Android device is still required. If the build fails, use the first failing dependency/toolchain error to make a targeted compatibility fix rather than disabling arbitrary modules.

## Download and test

After the workflow completes successfully:

1. Open the repository's Actions tab.
2. Open the successful **Termux ARM32 build** run.
3. Download `kynex-kcode-termux-arm32` and extract `kcode`.
4. In Termux, move it to a directory on PATH, then run:

```sh
mkdir -p "$HOME/.local/bin"
cp /path/to/kcode "$HOME/.local/bin/kcode"
chmod 755 "$HOME/.local/bin/kcode"
export PATH="$HOME/.local/bin:$PATH"
kcode --help
```

For persistence, add the PATH line to `~/.bashrc` (or the shell startup file you use).

## Current limitations

- The upstream Cargo package and internal executable target are still named `jcode`; the workflow copies the built executable to the user-facing filename `kcode`. A full internal rename is intentionally deferred until command parsing, updater paths, tests, scripts, and release packaging are audited.
- The ARM32 workflow is a build attempt, not a published stable release.
- The upstream project is large. Disabling default features reduces the build surface but does not guarantee a small binary or low memory use.
- Provider inference remains remote through configured APIs; Kynex is the local CLI/agent runtime.
- Do not use an ARM64 binary on a 32-bit Termux installation.

## License

This repository is a fork of jcode. Preserve the upstream MIT license and copyright notices in all redistributed builds.
