//! Serverless lanes (D45): a lane run starts from the job's own image, with `lane-bootstrap.sh`
//! as its command. The script installs missing tools, fetches the pinned gitlab-runner from the
//! deployment's bucket and runs `run-single` with the shell executor.

/// The bootstrap, shipped base64 encoded in [`SCRIPT_KEY`] of the run's environment.
pub const BOOTSTRAP: &str = include_str!("lane-bootstrap.sh");

/// The run's startup command: `/bin/sh -c` with a script that decodes [`SCRIPT_KEY`] and
/// evaluates it. Scaleway passes each element as one argument (D83).
pub const STARTUP_COMMAND: [&str; 3] = [
    "/bin/sh",
    "-c",
    "eval \"$(echo \"$CIBURST_LANE\" | base64 -d)\"",
];

/// Environment key with the base64 encoded [`BOOTSTRAP`].
pub const SCRIPT_KEY: &str = "CIBURST_LANE";
/// Environment key with the public URL of the runner object in the deployment's bucket.
pub const RUNNER_URL_KEY: &str = "CIBURST_RUNNER_URL";
/// Environment key with the runner's SHA-256 (`cloud_init::RUNNER_SHA256`).
pub const RUNNER_SHA256_KEY: &str = "CIBURST_RUNNER_SHA256";
/// Object key prefix of the runner binary in the deployment's bucket.
pub const RUNNER_PREFIX: &str = "ciburst/runner/";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_startup_command_evaluates_the_decoded_script() {
        assert_eq!(&STARTUP_COMMAND[..2], ["/bin/sh", "-c"]);
        assert!(STARTUP_COMMAND[2].contains(&format!("\"${SCRIPT_KEY}\"")));
        assert!(STARTUP_COMMAND[2].contains("base64 -d"));
    }

    #[test]
    fn the_bootstrap_reads_the_runner_keys() {
        for key in [
            RUNNER_URL_KEY,
            RUNNER_SHA256_KEY,
            "RUNNER_TOKEN",
            "CI_SERVER_URL",
        ] {
            assert!(BOOTSTRAP.contains(key), "{key}");
        }
        assert!(BOOTSTRAP.starts_with("#!/bin/sh\n"));
    }
}
