use std::borrow::Borrow;
use std::ops::Deref;

/// A text or lean text value.
///
/// Text and lean text values share this type. `lean` is `false` for text
/// values and `true` for lean text values. The flag participates in
/// equality.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Text {
    value: String,
    lean: bool,
}

impl Text {
    pub fn new(value: impl Into<String>) -> Self {
        Self { value: value.into(), lean: false }
    }

    pub fn lean(value: impl Into<String>) -> Self {
        Self { value: value.into(), lean: true }
    }

    /// True for lean text values, false for text values.
    pub fn is_lean(&self) -> bool {
        self.lean
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn into_string(self) -> String {
        self.value
    }

    pub fn len(&self) -> usize {
        self.value.len()
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    pub fn chars(&self) -> std::str::Chars<'_> {
        self.value.chars()
    }
}

impl Deref for Text {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl AsRef<str> for Text {
    fn as_ref(&self) -> &str {
        &self.value
    }
}

impl Borrow<str> for Text {
    fn borrow(&self) -> &str {
        &self.value
    }
}

impl From<String> for Text {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for Text {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<Text> for String {
    fn from(value: Text) -> Self {
        value.value
    }
}
