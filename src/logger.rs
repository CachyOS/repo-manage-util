use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::writer::BoxMakeWriter;
use tracing_subscriber::prelude::*;

/// Logs to stdout, or to stderr when `to_stderr` is set so that stdout can
/// carry machine-readable output.
pub fn init_logger(to_stderr: bool) {
    // set log level from RUST_LOG env var
    let env_filter = EnvFilter::try_from_default_env();

    // create subscriber env filter
    let subscriber_env_filter =
        env_filter.unwrap_or_else(|_| EnvFilter::new("info,sqlx::migrate=warn"));

    let writer = if to_stderr {
        BoxMakeWriter::new(std::io::stderr)
    } else {
        BoxMakeWriter::new(std::io::stdout)
    };

    // create log layer
    let stdout_log = tracing_subscriber::fmt::layer()
        .with_target(false)
        .without_time()
        .compact()
        .with_ansi_sanitization(false)
        .with_writer(writer);

    tracing_subscriber::registry().with(stdout_log).with(subscriber_env_filter).init();
}
