use std::path::Path;

use platform_api::config::{Config, init_cache_sizes};

#[test]
#[should_panic(expected = "already initialised")]
fn second_init_is_not_ignored() {
    let mut config = Config::load(Some(Path::new("config.toml")));

    config.cache_entity_capacity = 10;
    init_cache_sizes(&config);

    config.cache_entity_capacity = 20;
    init_cache_sizes(&config);
}
