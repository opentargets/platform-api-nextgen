use clap::Parser;
use platform_api::{
    AppState,
    config::{Args, Config, init_cache_sizes},
    logging, server,
};

#[tokio::main]
async fn main() {
    let config = Config::load(Args::parse().config.as_deref());
    logging::init(&config);
    init_cache_sizes(&config);
    tracing::info!(
        cache_request_size = config.cache_request_size,
        cache_entity_capacity = config.cache_entity_capacity,
        "cache sizes configured (0 = disabled)"
    );

    let app_state = AppState::new(config);

    server::http::serve(app_state).await;
}
