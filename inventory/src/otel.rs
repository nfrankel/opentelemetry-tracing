use async_trait::async_trait;
use http::Extensions;
use init_tracing_opentelemetry::Guard;
use reqwest::{Request, Response};
use reqwest_middleware::{Middleware, Next, Result};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_opentelemetry_instrumentation_sdk::http as otel_http;

/// Injects the current trace context (e.g. `traceparent`) into outgoing request
/// headers so that downstream services join the current trace.
///
/// `TracingMiddleware` (reqwest-tracing) also injects, but through the global
/// propagator of its own `opentelemetry` copy (0.32), while the subscriber is
/// initialized on the 0.33 copy — so its injection is a no-op here. The SDK's
/// `inject_context` consults the copy the propagator is registered on.
///
/// Must be registered after `TracingMiddleware`: injection then happens with
/// the client span current, so downstream server spans parent onto it.
/// Can be dropped once reqwest-tracing supports opentelemetry 0.33+
/// (truelayer/reqwest-middleware#288).
pub(crate) struct InjectTraceContext;

#[async_trait]
impl Middleware for InjectTraceContext {
    async fn handle(&self, mut req: Request, extensions: &mut Extensions, next: Next<'_>) -> Result<Response> {
        let cx = tracing::Span::current().context();
        otel_http::inject_context(&cx, req.headers_mut());
        next.run(req, extensions).await
    }
}

pub(crate) async fn shutdown_signal(_: Guard) {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::warn!("signal received, starting graceful shutdown");
}
