use axum::{
    Router, middleware,
    routing::{get, post},
};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod db;
mod handlers;
mod templates;

pub fn create_app(pool: Pool<SqliteConnectionManager>) -> Router {
    // 1. Routes that require authentication
    let admin_routes = Router::new()
        .route("/", get(handlers::admin_dashboard_handler))
        .route("/poll/create", post(handlers::create_poll_handler))
        .route("/poll/{id}", get(handlers::poll_management_handler))
        .route(
            "/poll/{id}/tokens/download",
            get(handlers::download_tokens_handler),
        )
        .route("/poll/{id}/close", post(handlers::close_poll_handler))
        .route("/poll/{id}/delete", post(handlers::delete_poll_handler))
        // Apply the auth middleware ONLY to these routes
        .layer(middleware::from_fn(handlers::admin_auth_middleware));

    // 2. Public routes that anyone can access without a session
    let public_routes = Router::new()
        .route(
            "/vote",
            get(handlers::voting_get_handler).post(handlers::voting_post_handler),
        )
        .route("/poll/{id}/results", get(handlers::poll_results_handler))
        .route(
            "/login",
            get(handlers::login_get_handler).post(handlers::login_post_handler),
        )
        .route("/logout", get(handlers::logout_handler));

    // 3. Combine them and provide the database pool state to everything
    Router::new()
        .merge(admin_routes)
        .merge(public_routes)
        .with_state(pool)
}
#[tokio::main]
async fn main() {
    // Initialize tracing subscriber
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "votex=debug,info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Setup SQLite connection pool
    let db_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "poll.db".to_string());
    let manager = SqliteConnectionManager::file(&db_path);
    let pool = Pool::new(manager).expect("Failed to create connection pool");

    // Initialize database tables
    db::init_db(&pool).expect("Failed to initialize database tables");
    println!("Database initialized successfully at {}", db_path);

    let app = create_app(pool);
    /*
    // Build routes
    let app = Router::new()
        .route("/", get(handlers::admin_dashboard_handler))
        .route("/poll/create", post(handlers::create_poll_handler))
        .route("/poll/:id", get(handlers::poll_management_handler))
        .route("/poll/:id/tokens/download", get(handlers::download_tokens_handler))
        .route("/poll/:id/close", post(handlers::close_poll_handler))
        .route("/poll/:id/delete", post(handlers::delete_poll_handler))
        .route("/vote", get(handlers::voting_get_handler).post(handlers::voting_post_handler))
        .route("/poll/:id/results", get(handlers::poll_results_handler))
        .with_state(pool);
    */

    // Run the server
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Server starting on http://localhost:{}", port);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
