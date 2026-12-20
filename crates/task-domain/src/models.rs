use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: usize,
    pub content: String,
    pub done: bool,
    pub creation_date: String,
    pub modification_date: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Context {
    pub id: usize,
    pub name: String,
    pub active: bool,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextCountTask {
    pub id: usize,
    pub name: String,
    pub task_count: u64,
    pub active: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextOnly {
    pub id: usize,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextRequest {
    pub name: String,
    pub active: bool,
    pub simple_create: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextUpdateRequest {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskRequest {
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskDoneRequest {
    pub done: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskRequestFull {
    pub content: String,
    pub context_id: i32,
    pub creation_date: String,
    pub modification_date: String,
}

impl Context {
    pub fn new(name: &str, size: usize) -> Self {
        Self {
            id: size + 1,
            name: name.to_owned(),
            tasks: vec![],
            active: true,
        }
    }
}
