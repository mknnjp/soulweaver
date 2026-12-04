use shared::{CommitNode, GitRef, RepoInfo};

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Message {
    ApiUrlChanged(String),
    LoadRepos,
    ReposFetched(Vec<RepoInfo>),
    RepoSelected(String),
    Connect,
    FetchStarted,
    FetchProgress(usize),
    FetchCompleted(Vec<CommitNode>, Vec<GitRef>),
    FetchFailed(String),
    CanvasEvent(iced::widget::canvas::Event),
    Scrolled(iced::widget::scrollable::RelativeOffset),
    ZoomIn,
    ZoomOut,
    ResetView,
    Close,
}
