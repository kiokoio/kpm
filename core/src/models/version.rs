//! Puts versions in order, so the latest of a list can be picked.
//!
//! A version is read as `v<number>.<number>...` with an optional `-<pre-release>` after it,
//! such as `v0.10.0` or `v0.2.0-rc.1`. Numbers are compared as numbers, so `v0.10.0` is later
//! than `v0.9.0`, and a pre-release is earlier than the release it leads up to.
use std::cmp::Ordering;

/// One dot-separated part of a version. A number is earlier than text.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// A part made only of digits.
    Number(u64),
    /// Any other part.
    Text(String),
}

/// Splits a dot-separated run of a version into its parts.
///
/// # Arguments
/// * `run` - the text to split, such as `0.10.0` or `rc.1`
///
/// # Returns
/// The parts in order.
fn parts(run: &str) -> Vec<Part> {
    run.split('.')
        .map(|part| match part.parse::<u64>() {
            Ok(number) => Part::Number(number),
            Err(_) => Part::Text(part.to_string()),
        })
        .collect()
}

/// Splits a version into its release parts and its pre-release parts.
///
/// # Arguments
/// * `version` - the version, with or without a leading `v`
///
/// # Returns
/// The release parts, and the pre-release parts when there are any.
fn split(version: &str) -> (Vec<Part>, Option<Vec<Part>>) {
    let version = version.strip_prefix('v').unwrap_or(version);
    match version.split_once('-') {
        Some((release, pre_release)) => (parts(release), Some(parts(pre_release))),
        None => (parts(version), None),
    }
}

/// Compares two versions.
///
/// # Arguments
/// * `left` - the first version
/// * `right` - the second version
///
/// # Returns
/// Whether the first version is earlier than, the same as, or later than the second.
pub fn compare_versions(left: &str, right: &str) -> Ordering {
    let (left_release, left_pre) = split(left);
    let (right_release, right_pre) = split(right);
    left_release
        .cmp(&right_release)
        .then_with(|| match (left_pre, right_pre) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(left_pre), Some(right_pre)) => left_pre.cmp(&right_pre),
        })
}

/// Picks the latest of a list of versions.
///
/// # Arguments
/// * `versions` - the versions to pick from
///
/// # Returns
/// The latest version, or `None` when the list is empty.
pub fn latest_version(versions: &[String]) -> Option<&String> {
    versions
        .iter()
        .max_by(|left, right| compare_versions(left, right))
}

// MARK:- Tests

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_numbers_are_compared_as_numbers() {
        assert_eq!(compare_versions("v0.10.0", "v0.9.0"), Ordering::Greater);
        assert_eq!(compare_versions("v0.1.2", "v0.1.10"), Ordering::Less);
        assert_eq!(compare_versions("v1.0.0", "v0.99.99"), Ordering::Greater);
        assert_eq!(compare_versions("v0.1.2", "v0.1.2"), Ordering::Equal);
    }

    #[test]
    fn test_the_leading_v_is_optional() {
        assert_eq!(compare_versions("0.1.2", "v0.1.2"), Ordering::Equal);
        assert_eq!(compare_versions("0.2.0", "v0.1.9"), Ordering::Greater);
    }

    #[test]
    fn test_a_pre_release_is_earlier_than_its_release() {
        assert_eq!(compare_versions("v0.2.0-rc.1", "v0.2.0"), Ordering::Less);
        assert_eq!(compare_versions("v0.2.0-rc.1", "v0.1.9"), Ordering::Greater);
        assert_eq!(
            compare_versions("v0.2.0-rc.2", "v0.2.0-rc.10"),
            Ordering::Less
        );
    }

    #[test]
    fn test_latest_version() {
        let versions: Vec<String> = ["v0.9.0", "v0.10.0", "v0.10.1-rc.1", "v0.2.0"]
            .map(String::from)
            .to_vec();

        assert_eq!(latest_version(&versions), Some(&"v0.10.1-rc.1".to_string()));
        assert_eq!(latest_version(&[]), None);
    }
}
