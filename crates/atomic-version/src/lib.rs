//! Semver string shared with the C++ `atomic_version()` ABI and CI.

/// Current Atomic version (contents of repo-root `VERSION`, trimmed).
pub fn version() -> &'static str {
    env!("ATOMIC_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_semver_triplet() {
        let v = version();
        let parts: Vec<&str> = v.split('.').collect();
        assert_eq!(parts.len(), 3, "expected semver triplet, got {v:?}");
        for part in parts {
            assert!(part.chars().all(|c| c.is_ascii_digit()), "got {v:?}");
        }
    }
}