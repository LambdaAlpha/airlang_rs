use crate::type_::Text;

/// A key-value pair.
///
/// The key is a text and the value is an arbitrary value.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct KeyValue<T> {
    key: Text,
    value: T,
}

impl<T> KeyValue<T> {
    pub fn new(key: impl Into<Text>, value: T) -> Self {
        Self { key: key.into(), value }
    }

    pub fn key(&self) -> &Text {
        &self.key
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn into_key(self) -> Text {
        self.key
    }

    pub fn into_value(self) -> T {
        self.value
    }
}
