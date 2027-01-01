//! Scope and declared-type resolution. See "Flexon AS3 to JS Semantics" (Prompt 0.5).

/// Crate name, used until the real API exists.
pub fn crate_name() -> &'static str {
    "as3c-resolve"
}
