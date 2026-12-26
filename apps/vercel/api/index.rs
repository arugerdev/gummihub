//! The same server as `gumminet serve`, for Vercel. How it is set up is in `docs/despliegue-red.md`.

use std::sync::Arc;

use tower::ServiceBuilder;
use vercel_runtime::Error;
use vercel_runtime::axum::VercelLayer;

fn main() -> Result<(), Error> {
    // Held here because its connections cannot be closed inside the runtime.
    let server = gumminet::server()?;
    let service = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(gumminet::router(Arc::clone(&server)));
    tokio::runtime::Runtime::new()?.block_on(vercel_runtime::run(service))
}
