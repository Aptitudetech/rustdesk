# Aptitude Remote Help - build & overlay notes

This is the **Aptitude Remote Help** branded build of the
[RustDesk](https://github.com/rustdesk/rustdesk) fork
(`https://github.com/Aptitudetech/rustdesk`). It targets the **Windows x86_64**
Flutter client, pre-configured for `remote.aptitude.cloud`.

> **Not pushed.** These changes are local to the build clone
> (`/home/frappe-user/rustdesk-fork-build`) only. Nothing has been committed or
> pushed. Review the diff, then push to `Aptitudetech/rustdesk` when ready.

## What the overlay changes (file list)

**Edited:**
- `Cargo.toml` - `[package]` authors/description, `[package.metadata.winres]`
  (ProductName/FileDescription/OriginalFilename/LegalCopyright),
  `[package.metadata.bundle]` (name/identifier).
- `flutter/pubspec.yaml` - description, `flutter_icons` image paths.
- `res/icon.png`, `res/32x32.png`, `res/64x64.png`, `res/128x128.png`,
  `res/128x128@2x.png` - overwritten with the Aptitude icon.

**Added:**
- `.gitignore` - negation rules (`!res/aptitude-icon.png`,
  `!flutter/assets/logo*.png`) so the new branded PNGs are committable despite
  the blanket `*png` ignore rule. Tracked `res/*.png` icons are unaffected.
- `res/aptitude-icon.png` - 256x256 Aptitude icon (master).
- `flutter/assets/logo.png`, `flutter/assets/logo_light.png`,
  `flutter/assets/logo_dark.png` - Aptitude wordmark (v1: same asset for all
  three).
- `branding/source_links.rs` - `APP_SOURCE_URL` / `APP_LICENSE` / `APP_VENDOR`
  constants.
- `branding/README.md` - full overlay/AGPL/rebase documentation.
- `.github/workflows/build-aptitude-remote.yml` - CI workflow.
- `APTITUDE_BUILD.md` - this file.

## How to build locally (Windows)

Mirrors the upstream README "Raw Steps to build" + the CI workflow.

```powershell
# 1. Rust + C++ build env (Visual Studio Build Tools, Desktop C++ workload).
# 2. vcpkg
git clone https://github.com/microsoft/vcpkg C:\vcpkg
C:\vcpkg\bootstrap-vcpkg.sh
$env:VCPKG_ROOT = "C:\vcpkg"
vcpkg install libvpx:x64-windows-static libyuv:x64-windows-static opus:x64-windows-static aom:x64-windows-static

# 3. Flutter (pinned 3.24.5) + patched rustdesk engine (see CI workflow steps).
# 4. Submodules
git submodule update --init --recursive

# 5. Generate the flutter_rust_bridge files (see .github/workflows/bridge.yml):
#    cargo install cargo-expand && cargo install flutter_rust_bridge_codegen --version 1.80.1 --features uuid --locked
#    flutter_rust_bridge_codegen --rust-input ./src/flutter_ffi.rs --dart-output ./flutter/lib/generated_bridge.dart --c-output ./flutter/macos/Runner/bridge_generated.h

# 6. Build the Flutter Windows bundle
python .\build.py --portable --flutter --skip-portable-pack --hwcodec --vram
# Output: .\flutter\build\windows\x64\runner\Release\
```

On Linux/macOS the Sciter or Flutter Linux flows in the upstream README apply
unchanged - this overlay only adds Windows branding.

## How CI builds it

`.github/workflows/build-aptitude-remote.yml` runs on every push to `master`
and via `workflow_dispatch`:

1. `generate-bridge` (ubuntu-22.04) - regenerates `flutter_rust_bridge` files
   with Flutter 3.22.3 and uploads them as `bridge-artifact`.
2. `build-aptitude-remote-windows` (windows-latest) - checks out with
   `submodules: recursive`, restores the bridge, installs LLVM, Flutter 3.24.5,
   the rustdesk patched windows-x64 engine, Rust 1.75, and vcpkg libs
   (libvpx/libyuv/opus/aom for `x64-windows-static`), then runs
   `python build.py --portable --flutter --skip-portable-pack --hwcodec --vram`
   and uploads the resulting `Release` bundle (plus `usbmmidd_v2`) as the
   workflow artifact **`AptitudeRemote-1.4.9-x86_64`**.

The version (1.4.9) matches `Cargo.toml` `[package] version`. Bump both
together when releasing. The built bundle is intended to be dropped into
`universal-installer/bin/` and wrapped by the Inno installer, which applies the
`--config` pre-configuration to `remote.aptitude.cloud`.

## AGPL-3.0 obligations

RustDesk is AGPL-3.0 (`LICENCE`). For every binary you distribute:

1. Keep `https://github.com/Aptitudetech/rustdesk` public and tagged at the
   exact commit shipped.
2. Surface an in-app source link + a `--source` CLI flag (see TODO below).
3. Keep the `LICENCE` file and copyright notice; `[package.metadata.winres]
   LegalCopyright` already credits "Aptitude Technologies. AGPL-3.0.".

See `branding/README.md` for the full AGPL wiring plan.

## TODOs left for a developer

1. **AGPL source-link wiring** (`branding/source_links.rs` is defined but not
   wired in):
   - `--source` CLI flag in `src/main.rs` (next to existing arg parsing) -
     print `APP_SOURCE_URL` / `APP_LICENSE` / `APP_VENDOR` and exit.
   - About dialog row in
     `flutter/lib/desktop/pages/desktop_setting_page.dart` (search for the
     About / `package_info_plus` block) showing the source URL + license.
   - Expose the Rust constants to Dart by adding accessors in
     `src/flutter_ffi.rs` and regenerating the bridge (CI `bridge.yml`).
   - Reference the module from the crate, e.g.
     `#[path = "../branding/source_links.rs"] mod source_links;` in `src/main.rs`.

2. **Baked-in default server `remote.aptitude.cloud`** (currently handled at
   install time by the Inno wrapper's `--config`; baking it in is optional
   hardening):
   - Edit `libs/hbb_common/src/config.rs:120`:
     `pub const RENDEZVOUS_SERVERS: &[&str] = &["remote.aptitude.cloud"];`
   - `libs/hbb_common` is a git submodule -> requires a forked submodule URL in
     `.gitmodules` (point at `Aptitudetech/hbb_common`) or a path/patch
     override. Left as TODO to avoid breaking the build in this overlay.
   - Also check `RS_PUB_KEY` at `libs/hbb_common/src/config.rs:121`: if
     `remote.aptitude.cloud` runs your own rustdesk-server, set the matching
     public key or the handshake will fail.

3. **Light/dark logo variants** - `flutter/assets/logo_light.png` and
   `logo_dark.png` currently both use the same wordmark; produce proper
   contrast-correct variants for v2.

4. **macOS / `res/mac-icon.png`** - this overlay only replaces the generic
   `res/*.png` icons used by the Windows build; `res/mac-icon.png` and
   `res/mac-tray-*-x2.png` are untouched. Replace them if you ship a macOS
   build.

## Not pushed

Nothing here has been `git commit`-ed or `git push`-ed. After review, push to
`Aptitudetech/rustdesk` (master) and the CI workflow will run automatically.
