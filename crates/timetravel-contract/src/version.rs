//! The contract version: one string, `major.minor`, such as `0.1` (BR1.3).

use crate::request::Operation;

/// The version of an error that no supported version was identified for, and of
/// every error built outside a decoded request (a command line argument, a read
/// or write failure, a caught panic, the WebAssembly start failure, the
/// encoder's fallback text). It stays `0.1` in this release (D2); the latest
/// version is [`LATEST_VERSION`].
pub const CURRENT_VERSION: &str = "0.1";

/// The latest version this build speaks. A request names one exact version;
/// there is no "latest" on the wire.
pub const LATEST_VERSION: &str = "0.8";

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
/// The operations are gated by version: `grid` is every version's, `resolve`
/// and `reexpress` exist from `0.2`, `locate` and `offset` from `0.3`, and
/// `phase`, `unphase`, `coincidence`, `window` and `count` from `0.4`
/// ([`ContractVersion::operations`]). A tempo written as a ratio, such as
/// `400/3`, is read from `0.5` ([`ContractVersion::tempo_forms`]). From `0.6`
/// positions may lie before the start of bar 1 ([`ContractVersion::position_domain`]).
/// From `0.7` a request may carry `changes`, a list of tempo and meter changes at
/// bar lines ([`ContractVersion::timeline_changes`]). From `0.8` the operations
/// `pulses` and `pulse-count` exist as well, and every `0.7` capability is kept.
///
/// # Examples
///
/// ```
/// use timetravel_contract::{
///     CURRENT_VERSION, ContractVersion, LATEST_VERSION, SUPPORTED_VERSIONS, is_major_minor,
/// };
///
/// assert_eq!(
///     SUPPORTED_VERSIONS,
///     ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
/// );
/// assert_eq!(CURRENT_VERSION, "0.1");
/// assert_eq!(LATEST_VERSION, "0.8");
///
/// // `99` is not written major.minor (`invalid-field`, rule `version-format`);
/// // `99.0` is, but it is not supported (`unsupported-version`).
/// assert!(!is_major_minor("99"));
/// assert!(is_major_minor("99.0"));
/// assert!(ContractVersion::parse("99.0").is_some_and(|version| !version.is_supported()));
/// assert!(ContractVersion::parse("0.1").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.2").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.3").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.4").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.5").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.6").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.7").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.8").is_some_and(|version| version.is_supported()));
/// assert!(ContractVersion::parse("0.9").is_some_and(|version| !version.is_supported()));
/// ```
pub const SUPPORTED_VERSIONS: [&str; 8] = [
    CURRENT_VERSION,
    "0.2",
    "0.3",
    "0.4",
    "0.5",
    "0.6",
    "0.7",
    LATEST_VERSION,
];

/// The forms a tempo text may take in a request of a given version
/// ([`ContractVersion::tempo_forms`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TempoForms {
    /// Decimal text only (`120`, `133.3`): versions `0.1` to `0.4`. A text with
    /// a slash is `invalid-field` with the rule `tempo-text`.
    DecimalOnly,
    /// Decimal text, or a ratio written `numerator/denominator` (`400/3`):
    /// from version `0.5`. A text with no slash is read by the decimal grammar
    /// exactly as in every earlier version.
    DecimalOrRatio,
}

/// Where the positions of a request of a given version may lie
/// ([`ContractVersion::position_domain`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PositionDomain {
    /// From bar 1 beat 1 (frame 0) onward: versions `0.1` to `0.5`. A bar below
    /// 1 is `positive-whole-number`, a signed frame or seconds text is
    /// `decimal-text`, and from `0.3` a derived target before bar 1 is
    /// `before-origin`.
    NonNegative,
    /// Up to 1,000 bars before bar 1 as well ([`crate::limits::PRE_ROLL_BARS`]): from
    /// version `0.6` (`0.7` included). Bar 1 beat 1 is still frame 0, bar 0 is the bar before it
    /// and a frame below 0 is written with a leading `-`.
    Signed,
}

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
    /// The version of an error with no identified version ([`CURRENT_VERSION`],
    /// `0.1`). It is what a 0.1 request names; a request that wants the latest
    /// contract names [`ContractVersion::latest`].
    #[must_use]
    pub fn current() -> Self {
        Self(CURRENT_VERSION.to_owned())
    }

    /// The latest version this build speaks ([`LATEST_VERSION`], `0.8`).
    #[must_use]
    pub fn latest() -> Self {
        Self(LATEST_VERSION.to_owned())
    }

    /// The operations this version defines, in the order the contract lists
    /// them: `grid` in every version, `resolve` and `reexpress` from `0.2`,
    /// `locate` and `offset` from `0.3`, and `phase`, `unphase`,
    /// `coincidence`, `window` and `count` from `0.4`, and `pulses` and
    /// `pulse-count` from `0.8`. A version this build does not support
    /// defines none. It is the set `operation` is checked
    /// against (step 3b), so a `0.3` request that names `phase` is refused
    /// with the `0.3` error, and a `0.2` request that names `locate` as it
    /// always was.
    #[must_use]
    pub fn operations(&self) -> &'static [Operation] {
        match self.0.as_str() {
            "0.1" => &[Operation::Grid],
            "0.2" => &[Operation::Grid, Operation::Resolve, Operation::Reexpress],
            "0.3" => &[
                Operation::Grid,
                Operation::Resolve,
                Operation::Reexpress,
                Operation::Locate,
                Operation::Offset,
            ],
            "0.4" | "0.5" | "0.6" | "0.7" => &Operation::ALL,
            "0.8" => &Operation::ALL_0_8,
            _ => &[],
        }
    }

    /// The forms a tempo text may take in a request of this version: decimal
    /// text only for `0.1` to `0.4`, decimal text or a ratio (`400/3`) from
    /// `0.5` (`0.8` included). A version this build does not support reads no ratio; it never
    /// reaches the tempo, because the version is checked first.
    ///
    /// This is the one place the tempo grammar is gated by version. Decoded and
    /// typed requests both reach it through `validate_timeline`, so the two
    /// agree by construction.
    #[must_use]
    pub fn tempo_forms(&self) -> TempoForms {
        match self.0.as_str() {
            "0.5" | "0.6" | "0.7" | "0.8" => TempoForms::DecimalOrRatio,
            _ => TempoForms::DecimalOnly,
        }
    }

    /// Where the positions of a request of this version may lie: from bar 1
    /// beat 1 onward for `0.1` to `0.5`, and up to 1,000 bars before it as well
    /// from `0.6` (`0.7` and `0.8` included). A version this build does not support reads
    /// no position; it never reaches one, because the version is checked first.
    ///
    /// This is the one place the position domain is gated by version. The
    /// decoder and the value checks of decoded and typed requests all read it, so
    /// the three agree by construction.
    #[must_use]
    pub fn position_domain(&self) -> PositionDomain {
        match self.0.as_str() {
            "0.6" | "0.7" | "0.8" => PositionDomain::Signed,
            _ => PositionDomain::NonNegative,
        }
    }

    /// Whether a request of this version may carry `changes`, a list of tempo
    /// and meter changes that each take effect at the start of a bar: only
    /// `0.7` and `0.8`. Before it the member is an unknown field (`unknown-field` at
    /// `changes`), whatever its value, and a version this build does not
    /// support never reaches the question, because the version is checked first.
    ///
    /// This is the one place a version selects this behaviour. The decoder and
    /// the value checks of decoded and typed requests all read it, so the three
    /// agree by construction.
    #[must_use]
    pub fn timeline_changes(&self) -> bool {
        matches!(self.0.as_str(), "0.7" | "0.8")
    }

    /// Whether this is version `0.1`: the version whose requests have no
    /// `operation` field and whose answers are the first slice's.
    #[must_use]
    pub fn is_0_1(&self) -> bool {
        self.0 == CURRENT_VERSION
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
