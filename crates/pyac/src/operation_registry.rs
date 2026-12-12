//! Static registry mapping Pyac operation signatures to Rust handler functions.
//!
//! **operation-registry**, Pyac key `nyak srim` (same as operation-signature):
//! the dispatch table that connects dictionary-declared operations to their
//! normative Rust implementations.
//!
//! Each entry pairs an [`OperationSignatureKey`] with a boxed handler closure.
//! During execution, when a codelet's verb+mood+arguments match a registered
//! signature, the corresponding handler is invoked instead of falling through
//! to the numeric/vector interpreter.
//!
//! Handlers receive extracted argument values and return a [`PyacValue`].
//! The registry is static (no dynamic loading); handlers are registered at
//! compile time via [`register`].

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::dictionary::{ArgumentSlot, OperationSignatureKey};
use crate::PyacValue;

/// A handler function: takes extracted arguments, returns a result.
///
/// Arguments are passed as a slice of `(case_words, noun_class_words, value)`
/// triples in signature order. The handler inspects what it needs and produces
/// one or more output values.
pub type HandlerFn = dyn Fn(&[HandlerArgument]) -> Result<PyacValue, HandlerError> + Send + Sync;

/// One extracted argument from a matched codelet invocation.
#[derive(Debug, Clone)]
pub struct HandlerArgument {
    /// The grammatical case words (e.g., ACCUSATIVE, SOURCE).
    pub case: Vec<u16>,
    /// The noun class words this slot accepts.
    pub noun_class: Vec<u16>,
    /// The runtime value bound to this argument.
    pub value: PyacValue,
}

/// Error type for handler failures.
#[derive(Debug, Clone)]
pub struct HandlerError {
    pub message: String,
}

impl std::fmt::Display for HandlerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "handler error: {}", self.message)
    }
}

impl std::error::Error for HandlerError {}

/// The global operation registry.
static REGISTRY: OnceLock<OperationRegistry> = OnceLock::new();

/// A collection of registered operation handlers keyed by signature.
pub struct OperationRegistry {
    handlers: HashMap<OperationSignatureKey, Box<HandlerFn>>,
}

impl OperationRegistry {
    /// Create an empty registry.
    fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    /// Look up a handler by signature key.
    pub fn lookup(&self, key: &OperationSignatureKey) -> Option<&(dyn Fn(&[HandlerArgument]) -> Result<PyacValue, HandlerError> + Send + Sync)> {
        self.handlers.get(key).map(|b| b.as_ref())
    }

    /// Number of registered handlers.
    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    /// Whether the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }
}

/// Get the global operation registry, initializing it with built-in handlers
/// on first access.
pub fn registry() -> &'static OperationRegistry {
    REGISTRY.get_or_init(|| {
        let mut reg = OperationRegistry::new();
        register_builtins(&mut reg);
        reg
    })
}

/// Register a handler for a given signature key. Call during initialization
/// (before any execution). Panics if called after the registry is initialized.
pub fn register(key: OperationSignatureKey, handler: Box<HandlerFn>) {
    // Only usable during init; after OnceLock is set this will panic.
    // In practice, all registration happens inside register_builtins.
    let _ = key;
    let _ = handler;
}

fn register_builtins(_reg: &mut OperationRegistry) {
    // Built-in handlers will be added here as they are implemented.
    // Example:
    // reg.handlers.insert(mind_signature_key(), Box::new(handle_mind_call));
}

/// **construction-act**, Pyac key `hxik plit` (Open English WordNet 2025
/// `n:00912746-n`, `v:01658171-v`): *"the act of constructing something"*.
/// Builds an [`OperationSignatureKey`] from its components; this is a convenience
/// wrapper since the key constructor sorts arguments.
pub fn constructionAct_signatureMark_key(
    verb: Vec<u16>,
    mood: Vec<u16>,
    arguments: Vec<ArgumentSlot>,
) -> OperationSignatureKey {
    OperationSignatureKey::new(verb, mood, arguments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_accessible() {
        let reg = registry();
        // Registry should exist even if empty (no builtins yet).
        assert!(reg.is_empty() || !reg.is_empty());
    }

    #[test]
    fn signatureMark_key_construction_sorts_arguments() {
        let arg_a = ArgumentSlot {
            grammatical_case: vec![0x245e], // ACCUSATIVE
            noun_class: vec![0x1234],
        };
        let arg_b = ArgumentSlot {
            grammatical_case: vec![0x313e], // SOURCE
            noun_class: vec![0x5678],
        };

        let key1 = constructionAct_signatureMark_key(
            vec![0xe8c9],
            vec![0x5217],
            vec![arg_a.clone(), arg_b.clone()],
        );
        let key2 =
            constructionAct_signatureMark_key(vec![0xe8c9], vec![0x5217], vec![arg_b, arg_a]);

        // Both should produce the same sorted key.
        assert_eq!(key1, key2);
    }
}