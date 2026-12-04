//! End-to-end test: the real client HTTP layer (`api::ApiClient`) talking to
//! the real server binary over TCP.

use soulweaver_client::api::ApiClient;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

struct ServerGuard(Child);

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::test]
async fn client_talks_to_server_end_to_end() {
    let manifest = env!("CARGO_MANIFEST_DIR"); // .../client
    let server_bin = Path::new(manifest).join("../target/debug/soulweaver-server");
    assert!(
        server_bin.exists(),
        "server binary not built yet: {}",
        server_bin.display()
    );
    let repo_root = Path::new(manifest)
        .join("..")
        .canonicalize()
        .expect("workspace root");

    let port = 18099u16;
    let child = Command::new(&server_bin)
        .arg("--listen")
        .arg(format!("127.0.0.1:{port}"))
        .arg("--repo")
        .arg(format!("test={}", repo_root.display()))
        .spawn()
        .expect("failed to spawn soulweaver-server");
    let _guard = ServerGuard(child);

    let base = format!("http://127.0.0.1:{port}");
    let client = ApiClient::new(&base).unwrap();

    // Wait until the server answers.
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if client.list_repos().await.is_ok() {
            break;
        }
        assert!(Instant::now() < deadline, "server did not start in time");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    // GET /api/repos via the client
    let repos = client.list_repos().await.expect("list_repos");
    assert!(
        repos.iter().any(|r| r.id == "test"),
        "expected repo id 'test' in {repos:?}"
    );

    // GET /api/repos/test/graph via the client
    let graph = client.fetch_graph("test").await.expect("fetch_graph");
    assert!(
        !graph.commits.is_empty(),
        "expected commits from the workspace repo"
    );
    assert!(
        !graph.refs.is_empty(),
        "expected branch/tag refs from the workspace repo"
    );

    // Unknown repo must surface as an error.
    let err = client.fetch_graph("no-such-repo").await;
    assert!(err.is_err(), "expected an error for unknown repo");
}
