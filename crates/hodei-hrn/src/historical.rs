//! Explicit adaptation of persisted legacy HRN strings.
//!
//! [`classify`](crate::migration::classify) is the conservative read gate: it
//! rejects ambiguous origins and never reinterprets a stored string. This
//! module is the explicit adapter behind that gate. A [`HistoricalHrn`]
//! bundles the original string with its origin; [`HistoricalHrn::adapt`]
//! converts only when the origin layout makes the conversion deterministic,
//! and the result ([`AdaptedHrn`]) keeps the original bytes next to the
//! canonical HRN so persisted data is never rewritten implicitly.
//!
//! Rejected conversions never lose the original: adaptation borrows the
//! [`HistoricalHrn`], so the caller can still persist or classify the raw
//! string and its origin after an error.

use thiserror::Error;

use crate::migration::Origin;
use crate::{Hrn, HrnError};

/// Why a historical HRN could not be adapted to a canonical HRN.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum AdaptationError {
    /// The string is not a syntactically valid HRN in any layout, or the
    /// swapped Audit Trail layout does not validate as a canonical HRN.
    #[error("invalid historical HRN: {0}")]
    Invalid(#[from] HrnError),

    /// The origin does not determine the meaning of the fields (Authz v1
    /// tenant position, unknown provenance, or Artifacts v1 with a region).
    #[error(
        "ambiguous origin: the HRN layout cannot be determined without provenance; \
         do not reinterpret it"
    )]
    AmbiguousOrigin,

    /// The origin is known, but this particular string still admits two
    /// readings and converting it would require a service decision.
    #[error("ambiguous conversion: {reason}")]
    AmbiguousConversion {
        /// Why conversion would be a guess for this string.
        reason: &'static str,
    },
}

/// A persisted HRN string together with the system that produced it.
///
/// Construction stores the raw string untouched; validation and conversion
/// happen in [`adapt`](Self::adapt). Keeping the original next to its origin
/// is the provenance record the canonical parser cannot infer from syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalHrn {
    original: String,
    origin: Origin,
}

impl HistoricalHrn {
    /// Preserve a persisted HRN string and its origin, without validating it.
    pub fn new(origin: Origin, original: impl Into<String>) -> Self {
        Self {
            original: original.into(),
            origin,
        }
    }

    /// The exact persisted string, byte for byte.
    pub fn original(&self) -> &str {
        &self.original
    }

    /// The system that produced [`original`](Self::original).
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// Convert to a canonical HRN when the origin layout makes the
    /// conversion deterministic, preserving the original string.
    ///
    /// Layouts:
    ///
    /// - `ArtifactsV2`: already canonical (service canonicalization only).
    /// - `ArtifactsV1`: identity only when the region is empty (the v1
    ///   alias); a non-empty region is ambiguous.
    /// - `AuditTrail`: tenant and region are swapped relative to the
    ///   contract, so the adapter swaps them back. Audit Trail serializes an
    ///   absent region as `global`, so a `global` in the region position is
    ///   rejected as ambiguous: turning it into the literal region `global`
    ///   or into the empty region is a service decision, not a conversion.
    /// - `HodeiAuthzV1` and `Unknown`: rejected. Nothing in the string or
    ///   the origin label proves that the tenant position is the account.
    pub fn adapt(&self) -> Result<AdaptedHrn, AdaptationError> {
        // Syntax first, in the canonical layout: a string that is not even
        // structurally an HRN is invalid under every origin. This also
        // bounds the length before any field is reinterpreted.
        let parsed = Hrn::parse(&self.original)?;

        let canonical = match self.origin {
            Origin::ArtifactsV2 => parsed,
            Origin::ArtifactsV1 if parsed.region().is_empty() => parsed,
            Origin::ArtifactsV1 => return Err(AdaptationError::AmbiguousOrigin),
            Origin::HodeiAuthzV1 | Origin::Unknown => {
                return Err(AdaptationError::AmbiguousOrigin);
            }
            Origin::AuditTrail => {
                // Canonical reading: region = tenant, account = region.
                // Audit Trail meaning: tenant = region field,
                // region = account field.
                if parsed.account() == "global" {
                    return Err(AdaptationError::AmbiguousConversion {
                        reason: "audit-trail serializes an absent region as 'global'; \
                                 converting it to the literal region 'global' or to the \
                                 empty region requires an explicit service decision",
                    });
                }
                // Hrn::new revalidates every field in canonical roles, so a
                // swapped layout that only looked plausible (for example an
                // upper-case region) is rejected instead of coerced.
                Hrn::new(
                    parsed.partition(),
                    parsed.service(),
                    parsed.account(),
                    parsed.region(),
                    parsed.resource_type(),
                    parsed.resource_path(),
                )?
            }
        };

        Ok(AdaptedHrn {
            original: self.original.clone(),
            origin: self.origin,
            canonical,
        })
    }
}

/// A historical HRN after explicit adaptation.
///
/// [`original`](Self::original) is the exact persisted string and
/// [`canonical`](Self::canonical) is its canonical form. They differ only
/// when the origin layout or service canonicalization rewrites the string;
/// keeping both is what makes the migration auditable and reversible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdaptedHrn {
    original: String,
    origin: Origin,
    canonical: Hrn,
}

impl AdaptedHrn {
    /// The exact persisted string this HRN was adapted from.
    pub fn original(&self) -> &str {
        &self.original
    }

    /// The origin declared when the string was preserved.
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// The canonical HRN obtained by adaptation.
    pub fn canonical(&self) -> &Hrn {
        &self.canonical
    }

    /// Whether adaptation changed the bytes (swap or canonicalization).
    pub fn rewrote_original(&self) -> bool {
        self.original != self.canonical.to_string()
    }
}
