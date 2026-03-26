// Copyright (c) Aptos Foundation
// Licensed pursuant to the Innovation-Enabling Source Code License, available at https://github.com/aptos-labs/aptos-core/blob/main/LICENSE

//! Common code for unused item checks.

/// Attribute names that suppress unused warnings for all item types.
/// - `deprecated`: Marks items that are deprecated but may not be removed.
pub const SHARED_SUPPRESSION_ATTRS: &[&str] = &["deprecated"];
