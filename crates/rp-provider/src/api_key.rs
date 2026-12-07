use std::fmt;

/// What an [`ApiKey`] shows in `{:?}` output, whatever it holds.
const REDACTED: &str = "***";

/// An API key for a provider.
///
/// The key keeps the exact bytes it was given: nothing is trimmed,
/// normalised or re-encoded, because a vendor rejects a key that is not the
/// one it issued. An empty or all-whitespace key is refused at
/// construction, so a value that can never authenticate is never stored.
///
/// Reading the key takes [`ApiKey::expose_secret`], which is deliberately
/// the only way to get at it: there is no `Display`, no `AsRef<str>`, no
/// `Serialize` and no `Deref`, so a key is never printed, formatted or
/// serialised by accident. `Debug` is implemented by hand and always prints
/// `ApiKey("***")`, whatever the key is and however long it is.
///
/// ```
/// use rp_provider::ApiKey;
///
/// let key = ApiKey::new("sk-live-0123456789")?;
///
/// assert_eq!(key.expose_secret(), "sk-live-0123456789");
/// assert_eq!(format!("{key:?}"), "ApiKey(\"***\")");
/// # Ok::<(), rp_provider::ApiKeyError>(())
/// ```
///
/// A key has no `Display`, so `{}` on one does not compile:
///
/// ```compile_fail
/// use rp_provider::ApiKey;
///
/// let key = ApiKey::new("sk-live-0123456789").unwrap();
/// println!("{}", key);
/// ```
#[derive(Clone)]
pub struct ApiKey(String);

impl ApiKey {
    /// Wraps a key.
    ///
    /// # Errors
    ///
    /// Returns [`ApiKeyError::Empty`] when the value is empty or made only
    /// of whitespace.
    pub fn new(value: impl Into<String>) -> Result<Self, ApiKeyError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(ApiKeyError::Empty);
        }
        Ok(Self(value))
    }

    /// The key as it was given.
    ///
    /// Call this at the point where the key is put on the wire (an
    /// `Authorization` header) or written to the file that stores it, and
    /// nowhere else.
    #[must_use]
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ApiKey").field(&REDACTED).finish()
    }
}

impl PartialEq for ApiKey {
    /// Compares key bytes without formatting or logging either value.
    /// Keys of different lengths are not equal.
    fn eq(&self, other: &Self) -> bool {
        let (mine, theirs) = (self.0.as_bytes(), other.0.as_bytes());
        if mine.len() != theirs.len() {
            return false;
        }
        mine.iter()
            .zip(theirs)
            .fold(0u8, |difference, (a, b)| difference | (a ^ b))
            == 0
    }
}

impl Eq for ApiKey {}

/// Why a key was not accepted.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApiKeyError {
    /// The value was empty or only whitespace. It never carries the value,
    /// which is empty anyway.
    #[error("an API key cannot be empty")]
    Empty,
}
