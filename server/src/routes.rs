use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
    routing::get,
    Router,
};
use shared::{GraphResponse, RepoInfo};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub repos: Arc<HashMap<String, String>>,
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/repos", get(list_repos))
        .route("/api/repos/{repo_id}/graph", get(get_graph))
        .with_state(state)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn list_repos(State(state): State<AppState>) -> Json<Vec<RepoInfo>> {
    let mut repos: Vec<RepoInfo> = state
        .repos
        .iter()
        .map(|(id, path)| RepoInfo {
            id: id.clone(),
            path: path.clone(),
        })
        .collect();
    repos.sort_by(|a, b| a.id.cmp(&b.id));
    Json(repos)
}

async fn get_graph(
    State(state): State<AppState>,
    Path(repo_id): Path<String>,
) -> Result<Json<GraphResponse>, ApiError> {
    let repo_path = state
        .repos
        .get(&repo_id)
        .ok_or(ApiError::NotFound(format!("unknown repository: {repo_id}")))?;

    if !crate::git::is_git_repo(repo_path) {
        return Err(ApiError::BadRequest(format!(
            "path '{repo_path}' is not a valid Git repository"
        )));
    }

    let commits = crate::git::fetch_commits(repo_path)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let refs = crate::git::fetch_refs(repo_path)
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(Json(GraphResponse { commits, refs }))
}

pub enum ApiError {
    NotFound(String),
    BadRequest(String),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            ApiError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// The workspace root (one level up from server/) is a git repository.
    fn test_state() -> AppState {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .canonicalize()
            .unwrap();
        let mut repos = HashMap::new();
        repos.insert("test".to_string(), repo_root.to_string_lossy().into_owned());
        AppState {
            repos: Arc::new(repos),
        }
    }

    async fn body_string(resp: Response) -> String {
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn health_ok() {
        let app = app(test_state());
        let resp = app
            .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert!(body_string(resp).await.contains("ok"));
    }

    #[tokio::test]
    async fn list_repos_contains_registered() {
        let app = app(test_state());
        let resp = app
            .oneshot(Request::get("/api/repos").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_string(resp).await;
        let repos: Vec<RepoInfo> = serde_json::from_str(&body).unwrap();
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].id, "test");
    }

    #[tokio::test]
    async fn graph_returns_commits_and_refs() {
        let app = app(test_state());
        let resp = app
            .oneshot(
                Request::get("/api/repos/test/graph")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = body_string(resp).await;
        let graph: GraphResponse = serde_json::from_str(&body).unwrap();
        assert!(!graph.commits.is_empty(), "expected commits from the repo");
        assert!(!graph.refs.is_empty(), "expected branch refs from the repo");
    }

    #[tokio::test]
    async fn unknown_repo_is_404() {
        let app = app(test_state());
        let resp = app
            .oneshot(
                Request::get("/api/repos/nope/graph")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }
}
