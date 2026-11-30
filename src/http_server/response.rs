use std::collections::HashMap;

pub struct Response {
    pub status: u16,
    pub body: String,
    pub headers: Option<HashMap<String, String>>,
}
