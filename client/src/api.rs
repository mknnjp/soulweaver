use anyhow::{Context, Result};
use shared::{GraphResponse, RepoInfo};

/// HTTP client for the Soulweaver Git API server.
pub struct ApiClient {
    base_url: String,
    http: reqwest::Client,
}

impl ApiClient {
    pub fn new(base_url: &str) -> Result<Self> {
        let base_url = base_url.trim_end_matches('/').to_string();
        if base_url.is_empty() {
            anyhow::bail!("API URL must not be empty");
        }
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self { base_url, http })
    }

    pub async fn list_repos(&self) -> Result<Vec<RepoInfo>> {
        let url = format!("{}/api/repos", self.base_url);
        let repos = self
            .http
            .get(&url)
            .send()
            .await
            .with_context(|| format!("GET {url} failed"))?
            .error_for_status()
            .with_context(|| format!("GET {url} returned an error status"))?
            .json::<Vec<RepoInfo>>()
            .await
            .with_context(|| format!("failed to parse response from {url}"))?;
        Ok(repos)
    }

    pub async fn fetch_graph(&self, repo_id: &str) -> Result<GraphResponse> {
        let url = format!("{}/api/repos/{}/graph", self.base_url, repo_id);
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .with_context(|| format!("GET {url} failed"))?
            .error_for_status()
            .with_context(|| format!("GET {url} returned an error status"))?;
        let graph = resp
            .json::<GraphResponse>()
            .await
            .with_context(|| format!("failed to parse response from {url}"))?;
        Ok(graph)
    }
}
