//! In-memory sequential operations: create, append, read, iterate, remove.
//!
//! Named after `kcot kyut` ("computer memory", unique translation).
//! Pyac key: `kcot kyut`. Dictionary lookup: *an electronic memory device*.

use super::{SequentialElement, SequentialPayload};

/// A named sequential collection of elements.
///
/// Maps to `rwoc rwuc` ("logical sequence", SUMO: List).
#[derive(Debug, Clone, PartialEq)]
pub struct Sequential {
    name: String,
    elements: Vec<SequentialElement>,
}

impl Sequential {
    /// Create an empty sequential with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            elements: Vec::new(),
        }
    }

    /// Return the name of this sequential.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Append a payload element at the next ordinal position.
    pub fn push(&mut self, payload: SequentialPayload) {
        let ordinal = self.elements.len() as u32 + 1;
        self.elements.push(SequentialElement { ordinal, payload });
    }

    /// Get a reference to the element at the given 1-based ordinal.
    pub fn get(&self, ordinal: u32) -> Option<&SequentialElement> {
        if ordinal == 0 {
            return None;
        }
        self.elements.get((ordinal - 1) as usize)
    }

    /// Return the number of elements.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Return true if empty.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Iterate over elements in ordinal order.
    pub fn iter(&self) -> std::slice::Iter<'_, SequentialElement> {
        self.elements.iter()
    }

    /// Remove the element at the given 1-based ordinal and reindex subsequent elements.
    /// Returns the removed element, or None if ordinal was out of bounds.
    pub fn remove(&mut self, ordinal: u32) -> Option<SequentialElement> {
        if ordinal == 0 {
            return None;
        }
        let idx = (ordinal - 1) as usize;
        if idx >= self.elements.len() {
            return None;
        }
        let removed = self.elements.remove(idx);
        // Reindex subsequent elements
        for (i, elem) in self.elements.iter_mut().enumerate().skip(idx) {
            elem.ordinal = i as u32 + 1;
        }
        Some(removed)
    }

    /// Consume self and return the inner elements vector.
    pub fn into_elements(self) -> Vec<SequentialElement> {
        self.elements
    }
}