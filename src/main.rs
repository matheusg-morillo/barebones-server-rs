use core::{convert::From, option::Option::None};
use std::collections::HashMap;
use std::sync::Arc;
mod http_server;

use http_server::{response::Response, route::Route};

fn handle_get() -> http_server::response::Response {
    http_server::response::Response {
        status: 200,
        body: String::new(),
        headers: None,
    }
}

fn main() {
    let mut server = http_server::Server::new(7878);
    let routes: HashMap<Route, fn() -> Response> = HashMap::from([(
        Route {
            method: "GET".to_string(),
            path: "/".to_string(),
        },
        handle_get as fn() -> Response,
    )]);
    server.add_routes(routes);
    server.serve_static(String::from("resources"));
    let _ = Arc::new(server).listen();
}
