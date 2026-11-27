use std::collections::HashMap;

#[derive(Debug)]
pub struct Request {
    pub method: String,
    pub target: String,
    #[allow(dead_code)]
    pub version: String,
    #[allow(dead_code)]
    pub headers: HashMap<String, String>,
}
