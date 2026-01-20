use axum::{Router, routing};
use tracing::Level;
use tracing_subscriber::{
    Layer, fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt,
};

#[tokio::main]
async fn main() {
    let _guard = {
        let crate_name = env!("CARGO_CRATE_NAME");

        let otel = tracing_opentelemetry::layer()
            .with_tracer(opentelemetry::trace::noop::NoopTracer::new());

        let (stdout, guard) = tracing_appender::non_blocking(std::io::stdout());
        let stdout = tracing_subscriber::fmt::layer()
            .with_writer(stdout)
            .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
            .with_filter(
                tracing_subscriber::filter::Targets::new()
                    .with_targets([(crate_name, Level::TRACE), ("tower_otel", Level::TRACE)]),
            )
            .with_filter(
                tracing_subscriber::filter::EnvFilter::builder()
                    .with_default_directive(Level::INFO.into())
                    .with_env_var("TRACING_OTEL_LOG")
                    .from_env_lossy(),
            );

        tracing_subscriber::registry()
            .with(otel)
            .with(stdout)
            .init();
        guard
    };

    let router = Router::new()
        .route(
            "/",
            routing::get(|| async {
                tracing::debug!("Handling request");
                "Hello, world!"
            }),
        )
        .layer(tower_otel::trace::HttpLayer::server(Level::INFO));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    tracing::info!("Server running on http://localhost:8080");
    axum::serve(listener, router).await.unwrap();
}
