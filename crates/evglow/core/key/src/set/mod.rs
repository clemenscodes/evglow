use crate::Key;
use alloc::collections::BTreeSet;
use alloc::collections::btree_set;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct KeySet {
    keys: BTreeSet<Key>,
}

impl Layer for KeySet {
    type Layer = DomainLayer;
}

impl ValueObject for KeySet {}

impl KeySet {
    pub fn insert_key(self, key: Key) -> Self {
        let Self { mut keys } = self;
        keys.insert(key);
        Self { keys }
    }

    pub fn remove_key(self, key: &Key) -> Self {
        let Self { mut keys } = self;
        keys.remove(key);
        Self { keys }
    }
}

impl FromIterator<Key> for KeySet {
    fn from_iter<Sequence: IntoIterator<Item = Key>>(sequence: Sequence) -> Self {
        let keys = BTreeSet::from_iter(sequence);
        Self { keys }
    }
}

impl IntoIterator for KeySet {
    type Item = Key;
    type IntoIter = btree_set::IntoIter<Key>;

    fn into_iter(self) -> Self::IntoIter {
        self.keys.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use fixture::key_factory;

    mod fixture {
        use crate::Key;
        use alloc::string::String;

        pub fn key_factory(name: &str) -> Key {
            Key::from(String::from(name))
        }
    }

    #[test]
    fn a_key_joins_and_leaves_a_set() {
        let key = key_factory("KEY_A");
        let next_key = key_factory("KEY_B");

        let key_set = KeySet::default()
            .insert_key(next_key.clone())
            .insert_key(key.clone())
            .insert_key(key.clone());
        let next_key_set = key_set.clone().remove_key(&next_key);

        let keys: Vec<Key> = key_set.into_iter().collect();
        assert_eq!(keys, [key.clone(), next_key]);
        assert_eq!(next_key_set, KeySet::from_iter([key]));
    }
}
