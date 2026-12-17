use crate::type_::Text;

/// An ordered map with text keys.
///
/// Iteration order is insertion order. Equality is order-sensitive.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Map<T> {
    entries: Vec<(Text, T)>,
}

impl<T> Map<T> {
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Text, &T)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn keys(&self) -> impl Iterator<Item = &Text> {
        self.entries.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.entries.iter().map(|(_, v)| v)
    }

    pub fn get(&self, key: impl AsRef<str>) -> Option<&T> {
        let key = key.as_ref();
        self.entries.iter().find(|(k, _)| k.as_str() == key).map(|(_, v)| v)
    }

    pub fn contains_key(&self, key: impl AsRef<str>) -> bool {
        self.get(key).is_some()
    }

    /// Insert a value. Returns `false` and leaves the map unchanged when the
    /// key already exists.
    pub fn insert(&mut self, key: impl Into<Text>, value: T) -> bool {
        let key = key.into();
        if self.contains_key(key.as_str()) {
            return false;
        }
        self.entries.push((key, value));
        true
    }

    pub fn into_entries(self) -> Vec<(Text, T)> {
        self.entries
    }
}

impl<T> Default for Map<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> IntoIterator for Map<T> {
    type Item = (Text, T);
    type IntoIter = std::vec::IntoIter<(Text, T)>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<T> FromIterator<(Text, T)> for Map<T> {
    /// Duplicate keys are ignored; the first value wins.
    fn from_iter<I: IntoIterator<Item = (Text, T)>>(iter: I) -> Self {
        let mut map = Self::new();
        for (key, value) in iter {
            map.insert(key, value);
        }
        map
    }
}
