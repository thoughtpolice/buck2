/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is dual-licensed under either the MIT license found in the
 * LICENSE-MIT file in the root directory of this source tree or the Apache
 * License, Version 2.0 found in the LICENSE-APACHE file in the root directory
 * of this source tree. You may select, at your option, one of the
 * above-listed licenses.
 */

use buck2_settings_derive::buck_settings_section;

/// What follows when the client infers, from the processes that started it,
/// that an AI agent ran the command directly.
#[buck_settings_section(name = "agent_detection", version = 0, scope = invocation)]
pub struct AgentDetection {
    /// Treats a command the client infers an AI agent ran directly as one
    /// given `--agent-context direct_call=true`, so the guards on direct calls
    /// cover agents that do not pass it. A command that passes `direct_call`
    /// itself, with any value, is taken at its word.
    #[setting(
        internal_default = false,
        oss_default = false,
        overridable_in(CommandLine, HomeLocalSettings, RepoLocalSettings)
    )]
    infer_direct_call: Option<bool>,
}

#[cfg(test)]
mod tests {
    use crate::BuckSettings;
    use crate::InvocationBuckSettings;
    use crate::parser::resolve_setting_flags;
    use crate::parser::table;

    #[test]
    fn disabled_unless_set() -> buck2_error::Result<()> {
        assert!(
            !BuckSettings::empty()
                .invocation
                .agent_detection
                .infer_direct_call()
        );
        for infer in [false, true] {
            let settings = resolve_setting_flags(vec![table(&format!(
                "[agent_detection]\ninfer_direct_call = {infer}"
            ))])?;
            assert_eq!(
                settings.invocation.agent_detection.infer_direct_call(),
                infer
            );
        }
        Ok(())
    }

    #[test]
    fn reaches_the_daemon_with_the_invocation() -> buck2_error::Result<()> {
        let current: BuckSettings = serde_json::from_value(serde_json::json!({
            "agent_detection": {"infer_direct_call": true},
        }))?;
        assert!(
            current
                .daemon
                .changes_from(&BuckSettings::default().daemon)
                .is_empty()
        );
        let request = serde_json::to_string(&current.invocation)?;
        assert_eq!(
            InvocationBuckSettings::from_request(Some(&request))?,
            current.invocation
        );
        Ok(())
    }
}
