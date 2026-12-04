use shared::{CommitNode, GitRef, RepoInfo};

#[derive(Debug, Clone, PartialEq, Default)]
pub enum ConnectionState {
    #[default]
    Disconnected,
    LoadingRepos,
    Fetching,
    Connected { api_url: String, repo_id: String },
    Error(String),
}

#[derive(Default)]
#[allow(dead_code)]
pub struct AppState {
    pub api_url_input: String,
    pub repos: Vec<RepoInfo>,
    pub selected_repo: Option<String>,
    pub connection: ConnectionState,
    pub commits: Vec<CommitNode>,
    pub refs: Vec<GitRef>,
    pub scroll_offset: iced::widget::scrollable::RelativeOffset,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
}
