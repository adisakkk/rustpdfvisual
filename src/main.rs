use axum::{
    response::Html,
    routing::{get, post, put},
    Router,
    middleware,
};
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

mod models;
mod handlers;
mod auth;
mod pdf_processor;

use handlers::*;
use auth::auth_middleware;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize database
    let database_url = "sqlite:./form_builder.db";
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    let state = AppState { db: pool };

    // Build our application with routes
    let app = Router::new()
        // Serve static files (HTML, CSS, JS)
        .nest_service("/static", ServeDir::new("static"))
        // Authentication routes (no middleware)
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/me", get(get_current_user))
        // Public form routes (no auth required for viewing/submitting)
        .route("/api/public/forms/:id", get(get_public_form))
        // Protected API routes (require authentication)
        .route("/api/forms", get(get_forms).post(create_form))
        .route("/api/forms/:id", get(get_form).put(update_form).delete(delete_form))
        .route("/api/forms/:id/submissions", get(get_form_submissions).post(submit_form))
        // PDF Template routes
        .route("/api/pdf-templates", post(upload_pdf_template))
        .route("/api/pdf-templates/:template_id", get(get_pdf_template))
        .route("/api/pdf-templates/:template_id/mappings", put(update_pdf_field_mappings))
        .route("/api/forms/:form_id/pdf-templates", get(get_form_pdf_templates))
        .route("/api/submissions/:submission_id/pdf", get(generate_filled_pdf))
        // PDF Form Builder routes
        .route("/api/pdf-forms", post(save_pdf_form))
        .route("/api/pdf-forms/:id", get(get_pdf_form).put(update_pdf_form))
        // Serve main HTML page
        .route("/", get(index_handler))
        .route("/login", get(login_handler))
        .route("/register", get(register_handler))
        .route("/builder", get(builder_handler))
        .route("/pdf_builder", get(pdf_builder_handler))
        .route("/preview", get(preview_handler))
        .route("/form/:id", get(form_view_handler))
        .layer(middleware::from_fn(auth_middleware))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("Server running on http://{}", addr);
    axum::serve(listener, app).await?;
    
    Ok(())
}

async fn index_handler() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn login_handler() -> Html<&'static str> {
    Html(include_str!("../static/login.html"))
}

async fn register_handler() -> Html<&'static str> {
    Html(include_str!("../static/register.html"))
}

async fn builder_handler() -> Html<&'static str> {
    Html(include_str!("../static/builder.html"))
}

async fn form_view_handler() -> Html<&'static str> {
    Html(include_str!("../static/form_view.html"))
}

async fn pdf_builder_handler() -> Html<&'static str> {
    Html(include_str!("../static/pdf_builder.html"))
}

async fn preview_handler() -> Html<&'static str> {
    Html(include_str!("../static/preview.html"))
}
