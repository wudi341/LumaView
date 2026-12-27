// Copyright 2022 The AccessKit Authors. All rights reserved.
// Licensed under the Apache License, Version 2.0 (found in
// the LICENSE-APACHE file) or the MIT license (found in
// the LICENSE-MIT file), at your option.

use serde::{Deserialize, Serialize};
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Type, Variant, names::UniqueName};

// https://gnome.pages.gitlab.gnome.org/at-spi2-core/libatspi/const.DBUS_PATH_NULL.html
const NULL_PATH: &str = "/org/a11y/atspi/null";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, OwnedVariant, Type, Variant)]
pub(crate) struct OwnedObjectAddress {
    bus_name: String,
    path: OwnedObjectPath,
}

impl OwnedObjectAddress {
    pub(crate) fn new(bus_name: &UniqueName, path: OwnedObjectPath) -> Self {
        Self {
            bus_name: bus_name.to_string(),
            path,
        }
    }

    pub(crate) fn null() -> Self {
        Self {
            bus_name: String::new(),
            path: ObjectPath::from_str_unchecked(NULL_PATH).into(),
        }
    }
}

impl Default for OwnedObjectAddress {
    fn default() -> Self {
        Self::null()
    }
}

#[cfg(test)]
impl OwnedObjectAddress {
    pub(crate) fn path_as_str(&self) -> &str {
        self.path.as_str()
    }

    pub(crate) fn name_as_str(&self) -> Option<&str> {
        (!self.bus_name.is_empty()).then_some(self.bus_name.as_str())
    }
}
