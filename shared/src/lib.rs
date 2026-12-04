use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RefType {
    #[default]
    Branch,
    Tag,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GitRef {
    pub name: String,
    pub ref_type: RefType,
    pub short_name: String,
    pub target: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitNode {
    pub hash: String,
    pub parents: Vec<String>,
    pub subject: String,
    pub author: String,
    pub timestamp: i64,
    #[serde(default)]
    pub lane: usize,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
}

/// A repository registered on the API server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoInfo {
    pub id: String,
    pub path: String,
}

/// Response of `GET /api/repos/:id/graph`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphResponse {
    pub commits: Vec<CommitNode>,
    pub refs: Vec<GitRef>,
}
