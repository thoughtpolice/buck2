/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is dual-licensed under either the MIT license found in the
 * LICENSE-MIT file in the root directory of this source tree or the Apache
 * License, Version 2.0 found in the LICENSE-APACHE file in the root directory
 * of this source tree. You may select, at your option, one of the
 * above-listed licenses.
 */

use buck2_e2e::prelude::*;

const IGNORING: &str = "Buck2 no longer reads it";

#[buck_test]
async fn test_removed_buckconfig_is_reported(buck: &Buck) -> anyhow::Result<()> {
    let result = buck.audit_config(&["buck2"]).await?;
    assert!(!result.stderr.contains(IGNORING), "{}", result.stderr);

    // A repository's own key of the same name is not Buck2's to judge.
    let result = buck
        .audit_config(&["--config", "mine.check_starlark_peak_memory=true"])
        .await?;
    assert!(!result.stderr.contains(IGNORING), "{}", result.stderr);

    let result = buck
        .audit_config(&["--config", "buck2.check_starlark_peak_memory=true"])
        .await?;
    assert!(
        result.stderr.contains(
            "Ignoring `buck2.check_starlark_peak_memory`: Buck2 no longer reads it. Build file \
             evaluation always checks its peak memory"
        ),
        "{}",
        result.stderr
    );

    std::fs::write(
        buck.cwd().join(".buckconfig.local"),
        "[buck2]\n  deduplicate_get_digests_ttl_calls = true\n",
    )?;
    let result = buck.audit_config(&["buck2"]).await?;
    assert!(
        result.stderr.contains(
            "Ignoring `buck2.deduplicate_get_digests_ttl_calls`: Buck2 no longer reads it"
        ),
        "{}",
        result.stderr
    );
    Ok(())
}

#[buck_test]
async fn test_removed_env_var_is_reported(buck: &Buck) -> anyhow::Result<()> {
    let result = buck.audit_config(&["buck2"]).await?;
    assert!(!result.stderr.contains(IGNORING), "{}", result.stderr);

    for name in ["BUCK2_SHARE_DAEMON", "BUCK2_DAEMON_GROUP"] {
        let result = buck.audit_config(&["buck2"]).env(name, "true").await?;
        assert!(
            result.stderr.contains(&format!(
                "Ignoring `{name}`: Buck2 no longer reads it. Daemons are shared with \
                 `share_daemon = true` in the `[buck2]` section of the root `.buckconfig`"
            )),
            "{}",
            result.stderr
        );
    }
    Ok(())
}
