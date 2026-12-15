# glib 0.18.5 compatibility security patch

Source: crates.io glib 0.18.5, upstream commit `42b9caf98e03ded086362d9653ca58fe94dc8658`.
License: MIT (see LICENSE).

GTK3/WebKitGTK 4.1 in the current Tauri runtime requires the glib 0.18 API.
This local source preserves that API and backports the two-line fix for
[RUSTSEC-2024-0429](https://rustsec.org/advisories/RUSTSEC-2024-0429.html)
from [gtk-rs/gtk-rs-core PR 1343](https://github.com/gtk-rs/gtk-rs-core/pull/1343).
`VariantStrIter::impl_get` now passes a mutable pointer to GLib's variadic output
parameter. No other library source changes were made.

The app's updater regression tests exercise forward, reverse, nth, nth_back and
last iteration in an optimized release build. Remove this vendored dependency
once the upstream Tauri GTK dependency chain can use glib >= 0.20.0.
