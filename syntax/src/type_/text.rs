use std::borrow::Borrow;
use std::ops::Deref;

/// A text or Id value.
///
/// Text and Id values share this type. `id` is `false` for text values and
/// `true` for Id values. The flag participates in equality.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Text {
    value: String,
    id: bool,
}

impl Text {
    pub fn new(value: impl Into<String>) -> Self {
        Self { value: value.into(), id: false }
    }

    pub fn id(value: impl Into<String>) -> Self {
        Self { value: value.into(), id: true }
    }

    pub fn is_id(&self) -> bool {
        self.id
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
