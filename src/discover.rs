//! Reading the framework's route table.

use laravel::routing::RouteTable;

use crate::route::RawRoute;

/// The application's routes in registration order, then its fallbacks.
#[must_use]
pub fn routes(table: &RouteTable) -> Vec<RawRoute> {
    table
        .iter()
        .map(|route| RawRoute {
            handler: route.handler.clone(),
            uri: route.uri.clone(),
            methods: route.methods.clone(),
            domain: route.domain.clone(),
        })
        .collect()
}
