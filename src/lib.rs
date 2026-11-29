//! OpenTelemetry trace export over OTLP/HTTP. The exporter reads the standard `OTEL_*`
//! environment variables (endpoint defaults to `http://localhost:4318`).

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_sdk::{
    Resource,
    trace::{SdkTracer, SdkTracerProvider},
};
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::registry::LookupSpan;

/// A tracing layer that exports spans, and the provider to flush on shutdown.
/// Call before starting the Tokio runtime: the OTLP HTTP client is a blocking one.
pub fn layer<S>(
    service: &str,
) -> Result<(OpenTelemetryLayer<S, SdkTracer>, SdkTracerProvider), String>
where
    S: tracing::Subscriber + for<'a> LookupSpan<'a>,
{
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .build()
        .map_err(|e| format!("OTLP exporter: {e}"))?;
    let provider = SdkTracerProvider::builder()
        .with_resource(
            Resource::builder()
                .with_service_name(service.to_string())
                .build(),
        )
        .with_batch_exporter(exporter)
        .build();
    let tracer = provider.tracer(service.to_string());
    Ok((tracing_opentelemetry::layer().with_tracer(tracer), provider))
}
