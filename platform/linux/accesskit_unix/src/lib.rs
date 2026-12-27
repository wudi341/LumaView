// Copyright 2022 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file) or the MIT license (found in
// the LICENSE-MIT file), at your option.

//! GPUI's asynchronous Linux adapter with the default zbus 6 runtime.
//! See platform/linux/README.md for the upstream revision and local changes.
#![cfg(any(target_os = "linux", target_os = "freebsd"))]
#![forbid(unsafe_code)]

mod adapter;
mod atspi;
mod context;
mod util;

pub use adapter::Adapter;
