use serde_json::json;
use taoh::prelude::*;

use crate::http::handlers::{app_info, openapi};

pub fn routes(route: &mut Router) {
    route.get("/bootstrap", app_info::show);
    route.get("/version", async || Json(json!({ "taoh": taoh::VERSION })));
    route.get("/openapi.json", openapi::spec);
    route.get("/docs", openapi::docs);
}
