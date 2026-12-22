use taoh::http::{Next, middleware};
use taoh::prelude::*;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
