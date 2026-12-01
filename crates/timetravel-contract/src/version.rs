//! The contract version: one string, `major.minor`, such as `0.1` (BR1.3).

/// The version this build speaks and the highest one it supports.
pub const CURRENT_VERSION: &str = "0.1";

/// Every supported version. A request names one exact version; there is no
/// "latest".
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
