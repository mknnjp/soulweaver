use iced::widget::{button, column, container, pick_list, row, scrollable, text, text_input};
use iced::{Element, Length, Task, Theme};
use soulweaver_client::api;
use soulweaver_client::canvas;
use soulweaver_client::graph;
use soulweaver_client::message::Message;
use soulweaver_client::state::{self, AppState};

fn main() -> iced::Result {
    env_logger::init();
    iced::application("Soulweaver — Git Graph Viewer", update, view)
        .theme(|_| Theme::Dark)
        .window_size((1280.0, 800.0))
        .run()
}

fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::ApiUrlChanged(v) => {
            state.api_url_input = v;
            Task::none()
        }
        Message::LoadRepos => {
            state.connection = state::ConnectionState::LoadingRepos;
            let base = state.api_url_input.clone();
            Task::perform(
                async move {
                    let client = api::ApiClient::new(&base)?;
                    client.list_repos().await
                },
                |result| match result {
                    Ok(repos) => Message::ReposFetched(repos),
                    Err(e) => Message::FetchFailed(e.to_string()),
                },
            )
        }
        Message::ReposFetched(repos) => {
            let first = repos.first().map(|r| r.id.clone());
            state.selected_repo = first;
            state.repos = repos;
            state.connection = state::ConnectionState::Disconnected;
            Task::none()
        }
        Message::RepoSelected(id) => {
            state.selected_repo = Some(id);
            Task::none()
        }
        Message::Connect => {
            let Some(repo_id) = state.selected_repo.clone() else {
                return Task::none();
            };
            state.connection = state::ConnectionState::Fetching;
            let base = state.api_url_input.clone();
            Task::perform(
                async move {
                    let client = api::ApiClient::new(&base)?;
                    client.fetch_graph(&repo_id).await
                },
                |result| match result {
                    Ok(graph) => Message::FetchCompleted(graph.commits, graph.refs),
                    Err(e) => Message::FetchFailed(e.to_string()),
                },
            )
        }
        Message::FetchCompleted(commits, refs) => {
            let mut layout = graph::GraphLayout::new(&commits);
            layout.assign_lanes();
            state.commits = layout.into_nodes();
            state.refs = refs;
            state.connection = state::ConnectionState::Connected {
                api_url: state.api_url_input.clone(),
                repo_id: state.selected_repo.clone().unwrap_or_default(),
            };
            Task::none()
        }
        Message::FetchFailed(e) => {
            state.connection = state::ConnectionState::Error(e);
            Task::none()
        }
        Message::CanvasEvent(_) => Task::none(),
        Message::Scrolled(_) => Task::none(),
        Message::ZoomIn => {
            state.zoom = (state.zoom + 0.2).clamp(0.1, 5.0);
            Task::none()
        }
        Message::ZoomOut => {
            state.zoom = (state.zoom - 0.2).clamp(0.1, 5.0);
            Task::none()
        }
        Message::ResetView => {
            state.zoom = 1.0;
            state.pan_x = 0.0;
            state.pan_y = 0.0;
            Task::none()
        }
        Message::Close => iced::exit(),
        Message::FetchStarted | Message::FetchProgress(_) => Task::none(),
    }
}

fn view(state: &AppState) -> Element<'_, Message> {
    let repo_options: Vec<String> = state.repos.iter().map(|r| r.id.clone()).collect();

    let connection_form = column![
        text("Soulweaver — Git Graph Viewer").size(20),
        row![
            text("API:"),
            text_input("http://127.0.0.1:8080", &state.api_url_input)
                .on_input(Message::ApiUrlChanged)
                .width(220),
            button("Load Repos").on_press(Message::LoadRepos).padding([6, 16]),
            text("Repo:"),
            pick_list(repo_options, state.selected_repo.clone(), Message::RepoSelected)
                .placeholder("select repository..."),
            button("View Graph")
                .on_press(Message::Connect)
                .padding([6, 16]),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(12);

    let status = match &state.connection {
        state::ConnectionState::Disconnected => "Disconnected".to_string(),
        state::ConnectionState::LoadingRepos => "Loading repositories...".to_string(),
        state::ConnectionState::Fetching => "Fetching git graph...".to_string(),
        state::ConnectionState::Connected { api_url, repo_id } => {
            format!(
                "Connected: {} / {} ({} commits)",
                api_url,
                repo_id,
                state.commits.len()
            )
        }
        state::ConnectionState::Error(e) => format!("Error: {}", e),
    };

    let graph_canvas = iced::widget::canvas(canvas::GitGraphCanvas::new(
        &state.commits,
        &state.refs,
    ))
    .width(Length::Fill)
    .height(Length::Fill);

    let canvas_with_scroll = scrollable(graph_canvas)
        .on_scroll(|viewport| Message::Scrolled(viewport.relative_offset()))
        .width(Length::Fill)
        .height(Length::Fill);

    let toolbar = row![
        button("+").on_press(Message::ZoomIn),
        button("-").on_press(Message::ZoomOut),
        button("Reset").on_press(Message::ResetView),
        text(format!("Zoom: {:.1}x", state.zoom)).size(14),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    column![
        container(connection_form).padding(12),
        container(toolbar).padding([0, 12]),
        container(canvas_with_scroll).padding(12),
        container(text(status).size(13)).padding([4, 12]),
    ]
    .spacing(8)
    .into()
}
