# Soulweaver

A Git commit-graph viewer. The desktop client (iced GUI) talks to a small
HTTP API server (Axum) that runs on the machine hosting your Git
repositories — no SSH keys or direct shell access needed from the client.

## Architecture

```
┌──────────────────┐   HTTP/JSON    ┌──────────────────────┐     ┌─────────┐
│  soulweaver-     │ ─────────────▶ │  soulweaver-server   │ ──▶ │ git     │
│  client (iced)   │                │  (Axum)              │     │ repos   │
└──────────────────┘                └──────────────────────┘     └─────────┘
```

Cargo workspace with three crates:

| Crate    | Path     | Description                                        |
|----------|----------|----------------------------------------------------|
| client   | `client/`  | iced desktop GUI; fetches the graph over HTTP    |
| server   | `server/`  | Axum API server; runs `git` on local repositories |
| shared   | `shared/`  | serde data types shared by client and server      |

## Server

```sh
cargo run -p soulweaver-server -- \
  --listen 127.0.0.1:8080 \
  --repo main=/srv/git/main.git \
  --repo dev=/srv/git/dev.git
```

API endpoints:

| Method | Path                          | Description                          |
|--------|-------------------------------|--------------------------------------|
| GET    | `/api/health`                 | health check                         |
| GET    | `/api/repos`                  | list registered repositories         |
| GET    | `/api/repos/{id}/graph`       | commits + branch/tag refs as JSON    |

## Client

```sh
cargo run -p soulweaver-client
```

Enter the server's API URL (e.g. `http://127.0.0.1:8080`), press
**Load Repos**, pick a repository, then **View Graph**.

## Development

```sh
cargo build --workspace
cargo test --workspace
```

## License

BSD 3-Clause License. See [LICENSE](./LICENSE) for details. © 2026 mknnjp.
