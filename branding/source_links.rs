// Aptitude Remote Help - branding / AGPL source-link constants.
//
// These constants are referenced by the About dialog and a `--source` CLI flag
// so the running binary can advertise the corresponding source code (required
// by AGPL-3.0 for distributed/conveyed binaries). They are intentionally kept
// in one place so rebrands only touch this file.
//
// TODO(agpl-wiring): These constants are defined but NOT yet wired into the
// runtime. See branding/README.md "AGPL wiring TODO" for the exact files/lines
// that need a small edit to surface them in the UI and CLI.

/// URL of the public source repository for this fork.
pub const APP_SOURCE_URL: &str = "https://github.com/Aptitudetech/rustdesk";

/// SPDX-style license identifier shipped with the binary.
pub const APP_LICENSE: &str = "AGPL-3.0";

/// Legal vendor / copyright holder name.
pub const APP_VENDOR: &str = "Aptitude Technologies";
