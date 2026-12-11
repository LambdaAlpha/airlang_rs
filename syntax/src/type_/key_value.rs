/// A key-value pair.
///
/// The key is a string and the value is an arbitrary value.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct KeyValue<T> {
    key: String,
    value: T,
}

impl<T> KeyValue<T> {
    pub fn new(key: impl Into<String>, value: T) -> Self {
        Self { key: key.into(), value }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn into_key(self) -> String {
        self.key
    }

    pub fn into_value(self) -> T {
        self.value
    }
}
