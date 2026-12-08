use crate::uninstaller::{run_full_uninstall, UninstallOptions};
use anyhow::Result;
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};

const INDEX_HTML: &str = include_str!("../ui/index.html");

async fn serve_index() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        INDEX_HTML,
    )
}

async fn api_uninstall_run(Json(opts): Json<UninstallOptions>) -> Json<Value> {
    let rep = tokio::task::spawn_blocking(move || run_full_uninstall(&opts))
        .await
        .unwrap_or_else(|e| crate::uninstaller::UninstallReport {
            ok: false,
            dry_run: true,
            restored_backups: 0,
            removed_extensions: 0,
            removed_harness_roots: 0,
            removed_shortcuts: 0,
            logs: vec![e.to_string()],
        });
    Json(serde_json::to_value(rep).unwrap_or(Value::Null))
}

pub fn run_desktop_app(title: &str, port: u16, headless: bool) -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let router = Router::new()
        .route("/", get(serve_index))
        .route("/api/uninstall/run", post(api_uninstall_run))
        .layer(cors);

    let (bound_addr, _server_handle) = rt.block_on(async {
        let listener = TcpListener::bind(("127.0.0.1", port)).await?;
        let addr = listener.local_addr()?;
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        anyhow::Ok((addr, handle))
    })?;

    let url = format!("http://{}", bound_addr);
    if headless {
        println!("ANTIGRAVITY_UNINSTALLER_URL={}", url);
        rt.block_on(async {
            let _ = tokio::signal::ctrl_c().await;
        });
        return Ok(());
    }

    #[cfg(windows)]
    {
        if open_native_windows_webview(title, &url).is_err() {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &url])
                .spawn();
            rt.block_on(async {
                let _ = tokio::signal::ctrl_c().await;
            });
        }
        return Ok(());
    }

    #[cfg(not(windows))]
    {
        let _ = title;
        println!("Antigravity Suite Uninstaller running at {}", url);
        let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
        rt.block_on(async {
            let _ = tokio::signal::ctrl_c().await;
        });
        Ok(())
    }
}

#[cfg(windows)]
fn open_native_windows_webview(title: &str, url: &str) -> Result<()> {
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoop};
    use tao::window::WindowBuilder;
    use wry::WebViewBuilder;

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(920.0, 740.0))
        .with_min_inner_size(LogicalSize::new(720.0, 560.0))
        .build(&event_loop)?;

    let _webview = WebViewBuilder::new()
        .with_url(url)
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
