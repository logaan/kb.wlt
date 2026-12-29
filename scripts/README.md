# Scripts

- [build](build) regenerates Wasm and builds the six flashable UF2s and checksums in `dist/release/`, or just regenerates Wasm with `--wasm-only`.
- [proof-sheet](proof-sheet) renders the checked-in components side by side in `dist/proof-sheet.png`. Pass a PNG path to change the output. Run `./scripts/build --wasm-only` first after editing Wavelet sources.
- [test](test) runs workspace tests, cross-checks, and release-script tests, or runs the QEMU probes with `--embedded`.
- [flash](flash) flashes a UF2 to a mounted bootloader volume using supplied paths or fuzzy-searchable tables. Install `fzf` for interactive selection (on macOS, `brew install fzf`). Type a keyboard, board, or filename to filter, use the arrow keys to select, then press Enter. Esc cancels. A sole bootloader volume is highlighted and still requires Enter to confirm. With several connected, filter by model or volume. Passing both paths skips the picker. On an S140 v6 nice!nano v2 the script uses Python 3 to check the UF2 against the board’s reported flash range before writing. On macOS it also checks for the returning Paintbrush or Toucan left USB keyboard when it can identify the bootloader port.
- [release](release) dispatches the GitHub Release workflow on `master` with `patch`, `minor`, `major`, or `set VERSION`.
- [clean](clean) removes local build outputs and stale artifacts.

## Helpers

- [ci/build-wasm](ci/build-wasm) regenerates the checked-in Wasm for firmware, the emulator, and tests.
- [ci/build-uf2](ci/build-uf2) builds the six production images and checksums from generated Wasm.
- [ci/ci-clang.sh](ci/ci-clang.sh) sets up Clang, libclang, and WABT on GitHub Actions runners.
- [ci/package-release.py](ci/package-release.py) packages the six release images into two install kits with instructions and checksums.
- [ci/release-version.py](ci/release-version.py) synchronizes the Cargo manifest versions and prepares release notes.
- [ci/test-embedded.sh](ci/test-embedded.sh) builds and runs the Braille and keyboard Cortex-M runtime probes in QEMU.
- [ci/tests/test_release_version.py](ci/tests/test_release_version.py) tests version validation and changelog handling.
