mod git;
mod routes;

use clap::Parser;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

/// Soulweaver Git API server.
///
/// Serves git repository data over HTTP so that clients (GUI, web, CLI)
/// do not need direct SSH access to the machine hosting the repositories.
#[derive(Parser, Debug)]
#[command(name = "soulweaver-server", version, about)]
struct Args {
    /// Address to listen on.
    #[arg(long, default_value = "127.0.0.1:8080")]
    listen: SocketAddr,

    /// Register a repository as `<id>=<path>`. Repeatable.
    /// Example: --repo main=/srv/git/main.git --repo dev=/srv/git/dev.git
    #[arg(long = "repo", value_name = "ID=PATH")]
    repos: Vec<String>,
}

fn parse_repo(spec: &str) -> anyhow::Result<(String, String)> {
    let (id, path) = spec
        .split_once('=')
        .ok_or_else(|| anyhow::anyhow!("invalid --repo '{spec}', expected <id>=<path>"))?;
    if id.is_empty() || path.is_empty() {
        anyhow::bail!("invalid --repo '{spec}', id and path must be non-empty");
    }
    Ok((id.to_string(), path.to_string()))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let args = Args::parse();

    let mut repos = HashMap::new();
    for spec in &args.repos {
        let (id, path) = parse_repo(spec)?;
        if !git::is_git_repo(&path) {
            anyhow::bail!("path '{path}' (repo '{id}') is not a valid Git repository");
        }
        log::info!("registered repo '{id}' -> {path}");
        repos.insert(id, path);
    }
    if repos.is_empty() {
        log::warn!("no repositories registered; pass --repo <id>=<path>");
    }

    let state = routes::AppState {
        repos: Arc::new(repos),
    };

    let app = routes::app(state);
    let listener = tokio::net::TcpListener::bind(args.listen).await?;
    log::info!("listening on http://{}", args.listen);
    axum::serve(listener, app).await?;
    Ok(())
}
