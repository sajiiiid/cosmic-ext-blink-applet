// SPDX-License-Identifier: MPL-2.0

use cosmic::cosmic_config::{self, CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry};

#[derive(Debug, Clone, CosmicConfigEntry, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    pub focus_mins: u32,
    pub rest_secs: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            focus_mins: 20,
            rest_secs: 20,
        }
    }
}
