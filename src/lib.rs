//! `nuc`: the mechanics of the NUC template. The rules are pure functions over values; every
//! effect lives in [`shell`] (ARCH-rules-hooks-plans-with-findings).

pub mod adr;
pub mod bash;
pub mod blobs;
pub mod branch;
pub mod budget;
pub mod check_lists;
pub mod config;
pub mod devcontainer;
pub mod explain;
pub mod finding;
pub mod format;
pub mod gate;
pub mod glob;
pub mod hook;
pub mod host;
pub mod identity;
pub mod issue;
pub mod markdown;
pub mod measure;
pub mod pin;
pub mod placement;
pub mod remap;
pub mod rules;
pub mod sense;
pub mod setup;
pub mod shell;
#[cfg(test)]
mod testing;
pub mod traceability;
pub mod upgrade;
