/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is dual-licensed under either the MIT license found in the
 * LICENSE-MIT file in the root directory of this source tree or the Apache
 * License, Version 2.0 found in the LICENSE-APACHE file in the root directory
 * of this source tree. You may select, at your option, one of the
 * above-listed licenses.
 */

//! Settings that Buck2 no longer reads. A value left behind for one of them does nothing, and
//! whoever set it has no other way to find that out.
//!
//! These are explicit lists because a repository defines buckconfig keys of its own: a key
//! Buck2 does not know is not a mistake. List a setting here when removing it, and say what
//! holds in its place when something does.

use crate::legacy_configs::configs::LegacyBuckConfig;
use crate::legacy_configs::key::BuckconfigKeyRef;

const SHARE_DAEMON: &str = "Daemons are shared with `share_daemon = true` in the `[buck2]` section of the root `.buckconfig`";
const CONTENT_BASED_PATHS: &str = "Outputs have content-based paths unless their declaration passes `has_content_based_path = False`";

const REMOVED_ENV_VARS: &[(&str, Option<&str>)] = &[
    ("BUCK2_SHARE_DAEMON", Some(SHARE_DAEMON)),
    ("BUCK2_DAEMON_GROUP", Some(SHARE_DAEMON)),
];

const REMOVED_BUCKCONFIGS: &[(BuckconfigKeyRef<'static>, Option<&str>)] = &[
    (
        buck2("action_has_content_based_path_default"),
        Some(CONTENT_BASED_PATHS),
    ),
    (
        buck2("check_starlark_peak_memory"),
        Some("Build file evaluation always checks its peak memory"),
    ),
    (
        buck2("declare_output_has_content_based_path_default"),
        Some(CONTENT_BASED_PATHS),
    ),
    (buck2("deduplicate_get_digests_ttl_calls"), None),
    (buck2("log_configured_graph_unconfigured_sketch"), None),
    (
        buck2("log_total_configured_graph_unconfigured_sketch"),
        None,
    ),
];

const fn buck2(property: &'static str) -> BuckconfigKeyRef<'static> {
    BuckconfigKeyRef {
        section: "buck2",
        property,
    }
}

fn warning(name: &str, now: Option<&str>) -> String {
    match now {
        Some(now) => format!("Ignoring `{name}`: Buck2 no longer reads it. {now}"),
        None => format!("Ignoring `{name}`: Buck2 no longer reads it"),
    }
}

/// A warning for each environment variable Buck2 no longer reads that `is_set` says is set.
pub fn removed_env_var_warnings(is_set: impl Fn(&str) -> bool) -> Vec<String> {
    REMOVED_ENV_VARS
        .iter()
        .filter(|(name, _)| is_set(name))
        .map(|(name, now)| warning(name, *now))
        .collect()
}

/// A warning for each buckconfig key Buck2 no longer reads that `root_config` sets.
pub fn removed_buckconfig_warnings(root_config: &LegacyBuckConfig) -> Vec<String> {
    REMOVED_BUCKCONFIGS
        .iter()
        .filter(|(key, _)| root_config.get(*key).is_some())
        .map(|(key, now)| warning(&key.to_string(), *now))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::legacy_configs::configs::testing::parse;
    use crate::removed_settings::REMOVED_BUCKCONFIGS;
    use crate::removed_settings::REMOVED_ENV_VARS;
    use crate::removed_settings::removed_buckconfig_warnings;
    use crate::removed_settings::removed_env_var_warnings;

    #[test]
    fn warns_about_each_removed_env_var_that_is_set() {
        assert!(removed_env_var_warnings(|_| false).is_empty());
        assert_eq!(
            removed_env_var_warnings(|name| name == "BUCK2_DAEMON_GROUP"),
            [
                "Ignoring `BUCK2_DAEMON_GROUP`: Buck2 no longer reads it. Daemons are shared with \
                 `share_daemon = true` in the `[buck2]` section of the root `.buckconfig`"
            ]
        );
        assert_eq!(
            removed_env_var_warnings(|_| true).len(),
            REMOVED_ENV_VARS.len()
        );
    }

    #[test]
    fn warns_about_each_removed_buckconfig_that_is_set() -> buck2_error::Result<()> {
        let unrelated = parse(
            &[(
                "config",
                "[buck2]\nshare_daemon = true\n[repository_defined]\ncheck_starlark_peak_memory = true\n",
            )],
            "config",
        )?;
        assert!(removed_buckconfig_warnings(&unrelated).is_empty());

        let config = parse(
            &[(
                "config",
                "[buck2]\ncheck_starlark_peak_memory = false\ndeduplicate_get_digests_ttl_calls = true\n",
            )],
            "config",
        )?;
        assert_eq!(
            removed_buckconfig_warnings(&config),
            [
                "Ignoring `buck2.check_starlark_peak_memory`: Buck2 no longer reads it. Build \
                 file evaluation always checks its peak memory",
                "Ignoring `buck2.deduplicate_get_digests_ttl_calls`: Buck2 no longer reads it",
            ]
        );

        let all = REMOVED_BUCKCONFIGS
            .iter()
            .map(|(key, _)| format!("[{}]\n{} = true\n", key.section, key.property))
            .collect::<String>();
        let all = parse(&[("config", &all)], "config")?;
        assert_eq!(
            removed_buckconfig_warnings(&all).len(),
            REMOVED_BUCKCONFIGS.len()
        );
        Ok(())
    }
}
