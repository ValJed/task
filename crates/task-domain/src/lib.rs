//! Shared domain types for the task ecosystem.

pub mod models;

pub use models::{
    Context, ContextCountTask, ContextOnly, ContextRequest, ContextUpdateRequest, Task,
    TaskDoneRequest, TaskRequest, TaskRequestFull,
};
