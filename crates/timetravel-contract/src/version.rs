//! The contract version: one string, `major.minor`, such as `0.1` (BR1.3).

/// The version this build speaks and the highest one it supports. Every result
/// and every error this build writes carries it.
pub const CURRENT_VERSION: &str = "0.1";

/// Every supported version. A request names one exact version; there is no
/// "latest".
///
/// A well-formed version outside this list is `unsupported-version`, and that
/// error lists this set in `supportedVersions`; a version not written
/// `major.minor` is `invalid-field` with the rule `version-format`. The
/// contract's rules for new versions: an additive change (a new optional
/// field) raises the minor number; until the owner declares 1.0 a new version
/// may also break compatibility, and from 1.0 a breaking change needs a new
/// major version.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{CURRENT_VERSION, ContractVersion, SUPPORTED_VERSIONS, is_major_minor};
///
/// assert_eq!(SUPPORTED_VERSIONS, ["0.1"]);
/// assert_eq!(CURRENT_VERSION, "0.1");
///
/// // `99` is not written major.minor (`invalid-field`, rule `version-format`);
/// // `99.0` is, but it is not supported (`unsupported-version`).
/// assert!(!is_major_minor("99"));
/// assert!(is_major_minor("99.0"));
/// assert!(ContractVersion::parse("99.0").is_some_and(|version| !version.is_supported()));
/// assert!(ContractVersion::parse("0.1").is_some_and(|version| version.is_supported()));
/// ```
pub const SUPPORTED_VERSIONS: [&str; 1] = [CURRENT_VERSION];

/// A contract version in the `major.minor` form. A value can be well formed and
/// still unsupported (`99.0`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContractVersion(String);

/// Whether `text` is written `major.minor`: ASCII digits, one dot, ASCII digits.
#[must_use]
pub fn is_major_minor(text: &str) -> bool {
    let mut parts = text.split('.');
    let (Some(major), Some(minor), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    digits(major) && digits(minor)
}

impl ContractVersion {
    /// The version this build speaks.
    #[must_use]
    pub fn current() -> Self {
        Self(CURRENT_VERSION.to_owned())
    }

    /// Reads a version written `major.minor`, or `None` when it is not.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        is_major_minor(text).then(|| Self(text.to_owned()))
    }

    /// The version as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this build supports the version.
    #[must_use]
    pub fn is_supported(&self) -> bool {
        SUPPORTED_VERSIONS.contains(&self.0.as_str())
    }
}
