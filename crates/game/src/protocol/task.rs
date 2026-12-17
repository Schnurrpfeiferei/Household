//! Whose a task or a recipe is. The rest of the tasks' wire types are the
//! server's own.

use serde::{Deserialize, Serialize};

/// Whose a task is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum TaskSpace {
    Personal,
    Household(u64),
}
