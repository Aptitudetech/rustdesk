# Aptitude Remote Help - branding overlay

This directory documents the branding overlay applied on top of the upstream
RustDesk source tree to produce the **Aptitude Remote Help** Windows client.
The overlay is intentionally minimal and isolated so it can be rebased onto
future upstream `rustdesk/rustdesk` releases with low conflict risk.

The fork lives at <https://github.com/Aptitudetech/rustdesk>.

## What this overlay changes

| File | Change |
| --- | --- |
| `Cargo.toml` | `[package]` authors add `Aptitude Technologies`, description -> `Aptitude Remote Help (forked from RustDesk, AGPL-3.0)`. `[package.metadata.winres]` ProductName/FileDescription/OriginalFilename/LegalCopyright -> Aptitude values (`aptitude-remote.exe`). `[package.metadata.bundle]` name -> `Aptitude Remote Help`, identifier -> `com.aptitudetech.remotehelp` (icon paths kept as `res/*.png`). |
| `flutter/pubspec.yaml` | `description` -> `Aptitude Remote Help`. `flutter_icons.image_path` and `flutter_icons.macos.image_path` -> `../res/aptitude-icon.png`. `name` stays `flutter_hbb` (internal package name, not user-visible). |
| `res/aptitude-icon.png` | NEW 256x256 icon rendered from the Aptitude favicon. |
| `res/icon.png`, `res/32x32.png`, `res/64x64.png`, `res/128x128.png`, `res/128x128@2x.png` | OVERWRITTEN with the Aptitude icon (resized copies of `res/aptitude-icon.png`) so every Windows resource/embed picks up the brand. |
| `flutter/assets/logo.png`, `flutter/assets/logo_light.png`, `flutter/assets/logo_dark.png` | NEW, copied from the Aptitude wordmark logo. v1 uses one asset for all three; light/dark variants are a future TODO. |
| `branding/source_links.rs` | NEW Rust constants `APP_SOURCE_URL`, `APP_LICENSE`, `APP_VENDOR` for the About dialog / `--source` CLI flag. |
| `.github/workflows/build-aptitude-remote.yml` | NEW GitHub Actions workflow that builds the branded Windows (x86_64) Flutter bundle on `windows-latest`. |
| `APTITUDE_BUILD.md` | NEW top-level build/AGPL/TODO summary. |

## Conflict-zone files (rebase watchlist)

When rebasing onto upstream, these are the files most likely to conflict
because both this overlay and upstream touch them:

- `Cargo.toml` (metadata blocks)
- `res/icon.png`, `res/32x32.png`, `res/64x64.png`, `res/128x128.png`, `res/128x128@2x.png`
- `flutter/assets/logo*.png` (new files - no conflict, but upstream may add its own)
- `flutter/pubspec.yaml` (description + flutter_icons block)

Everything else under `branding/` and the new workflow are additive only.

## AGPL-3.0 obligations

RustDesk is licensed under AGPL-3.0 (`LICENCE`). Distributing a conveyed
binary of this fork requires:

1. **Publish the fork source** - the complete corresponding source for the
   exact binary you ship must remain publicly available at
   <https://github.com/Aptitudetech/rustdesk>. Keep this repo public and
   tagged at the commit used for each release.
2. **In-app source link** - the running binary must offer the user a way to
   get the source. `branding/source_links.rs` defines `APP_SOURCE_URL` for
   this. See the wiring TODO below.
3. **`--source` CLI flag** - print the source URL + license to stdout when the
   binary is run with `--source`. See the wiring TODO below.
4. **License notice** - keep the AGPL-3.0 `LICENCE` file and copyright notice
   intact (the `[package.metadata.winres] LegalCopyright` already credits
   "Aptitude Technologies" alongside the AGPL-3.0 license).

## AGPL wiring TODO (low-risk, left for a developer)

`branding/source_links.rs` defines the constants but they are **not** wired
into the runtime yet, to keep this overlay free of deep source edits. A
developer should make the following small edits:

- **`--source` CLI flag**: argument parsing lives in
  `src/main.rs` (see the existing `clap`/manual arg parsing near the top of
  `fn main()`). Add a `--source` arm that prints
  `APP_SOURCE_URL` / `APP_LICENSE` / `APP_VENDOR` and exits. Reference the
  constants via `#[path = "../branding/source_links.rs"] mod source_links;`
  (or move the file into `src/`). Exact file: `src/main.rs` (search for the
  existing `--version`/`--help` style arg handling).
- **About dialog**: the Flutter About box is rendered from
  `flutter/lib/common/widgets/destop_title.dart` / the About entry in
  `flutter/lib/models/input_source_model.dart` is NOT it - the real About
  dialog is built in `flutter/lib/desktop/pages/desktop_setting_page.dart`
  (search for `About` / `package_info_plus`). Add a row showing
  `APP_SOURCE_URL` and `APP_LICENSE`. The Rust constants must be exposed to
  Dart through `src/flutter_ffi.rs` + `flutter/lib/generated_bridge.dart`
  (regenerate the bridge after editing - see CI `bridge.yml`).
- **Rust-side reference**: to use `source_links.rs` from the crate, either
  `#[path = "branding/source_links.rs"] mod source_links;` in `src/main.rs`
  or `include!` it from `src/common.rs` (where other app metadata lives,
  e.g. the `APP_NAME`/version constants near `src/common.rs:1083`).

These edits are mechanical but touch UI/networking-adjacent files, so they are
deliberately left as TODOs to avoid breaking the build in this overlay pass.

## Default rendezvous/relay server TODO (baked-in `remote.aptitude.cloud`)

RustDesk resolves its default ID/rendezvous server with this precedence
(`libs/hbb_common/src/config.rs`, `get_rendezvous_servers()` ~line 940-960):

1. `custom-rendezvous-server` config option (user-set)
2. `PROD_RENDEZVOUS_SERVER` runtime override
3. `rendezvous-servers` legacy config option
4. **compiled-in constant `RENDEZVOUS_SERVERS`** at
   **`libs/hbb_common/src/config.rs:120`**:
   `pub const RENDEZVOUS_SERVERS: &[&str] = &["rs-ny.rustdesk.com"];`

For a true baked-in default of `remote.aptitude.cloud`, the conservative
single-line edit is:

```rust
// libs/hbb_common/src/config.rs:120
pub const RENDEZVOUS_SERVERS: &[&str] = &["remote.aptitude.cloud"];
```

This is **not applied here** because `libs/hbb_common` is a git submodule
pointed at `rustdesk/hbb_common`; editing it requires either a forked
submodule URL (`.gitmodules`) or a `[patch.crates-io]`/path override, which
is a deeper change than this overlay targets. It is left as a documented
TODO so the build stays green. The branded installer is expected to be
pre-configured to `remote.aptitude.cloud` at install time by the Inno wrapper
(via `--config`), which is the recommended low-risk path; baking the constant
is an optional hardening step.

When implemented, also verify the public key pin: `RS_PUB_KEY` at
`libs/hbb_common/src/config.rs:121` is RustDesk's hosted-server key. If
`remote.aptitude.cloud` runs your own rustdesk-server, set the matching
public key or the handshake will fail. Document this in the release notes.

## Upstream rebase notes

- The overlay is confined to the files listed above; no `src/` Rust logic or
  `flutter/lib/` Dart logic is modified (only metadata + assets).
- After an upstream rebase, re-apply: the `Cargo.toml`/`pubspec.yaml` edits,
  re-copy the icon/logo assets over the upstream ones, and re-check the
  `config.rs:120` line number (it moves with upstream changes).
- The CI workflow mirrors upstream `.github/workflows/flutter-build.yml`
  `build-for-windows-flutter` (x86_64) job plus `bridge.yml`; update the
  pinned action versions / vcpkg commit id when bumping alongside upstream.
