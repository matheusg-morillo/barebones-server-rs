use core::str::Split;
use std::{
    collections::HashMap,
    fs,
    io::BufRead,
    io::BufReader,
    io::Write,
    net::{TcpListener, TcpStream},
    thread,
};

use std::sync::Arc;

pub mod constants;
pub mod request;
pub mod response;
pub mod route;
mod utils;

use constants::*;
use request::Request;
use response::Response;
use route::Route;

pub struct Server {
    port: u16,
    routes: HashMap<Route, fn() -> Response>,
}

impl Server {
    fn handle_connection(&self, stream: &mut TcpStream) {
        println!("Handling connection");

        let request = Self::read_request(&stream).unwrap();
        println!("{:#?}", request);

        let response = self.handle_request(&request).unwrap();

        let response = format!(
            "HTTP/1.1 {} {}{}\
                            Date: {}{}\
                            Server: {}{}\
                            Content-Type: {}{}\
                            Content-Length: {}{}\
                            Cache-Control: {}{}\
                            Connection: {}{}\
                            {}\
                            {}",
            response.status,
            utils::reason_phrase(response.status),
            CRLF,
            utils::get_date().unwrap(),
            CRLF,
            SERVER_NAME,
            CRLF,
            "text/html;charset=utf-8",
            CRLF,
            response.body.len(),
            CRLF,
            "no-store",
            CRLF,
            "keep-alive",
            CRLF,
            CRLF,
            response.body,
        );

        stream.write_all(response.as_bytes()).unwrap();
    }

    fn read_request(stream: &TcpStream) -> Result<Request, &'static str> {
        let mut buf_reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        let mut headers_complete = false;
        let mut headers: HashMap<String, String> = HashMap::new();

        let bytes = buf_reader.read_line(&mut line).unwrap();

        if bytes == 0 {
            return Err("Empty request");
        }

        let (method, target, version) = {
            let mut request: Split<&str> = line.split(" ");
            match (
                request.next(),
                request.next(),
                request.next(),
                request.next(),
            ) {
                (Some(m), Some(t), Some(v), None) => {
                    Ok((m.to_string(), t.to_string(), v.trim().to_string()))
                }
                _ => Err("malformed request"),
            }
        }?;

        line.clear();

        while !headers_complete {
            let lines = buf_reader.read_line(&mut line).unwrap();

            if line == "\r\n" || lines == 0 {
                headers_complete = true
            } else {
                line = line.trim_end().to_string();
                let header_option = line.split_once(":");
                if let Some((k, v)) = header_option {
                    headers.insert(k.trim().to_string(), v.trim().to_string());
                }
            }

            line.clear();
        }
        return Ok(Request {
            method: method.to_string(),
            target: target.to_string(),
            version: version.to_string(),
            headers: headers,
        });
    }

    fn handle_request(&self, request: &Request) -> Result<Response, std::io::Error> {
        let route = Route {
            method: request.method.clone(),
            path: request.target.clone(),
        };

        let response = self.routes[&route]();
        Ok(response)
    }

    fn get_index() -> Result<String, std::io::Error> {
        return fs::read_to_string("resources/index.html");
    }

    pub fn new(port: u16) -> Server {
        Server {
            port: port,
            routes: HashMap::new(),
        }
    }

    pub fn add_routes(&mut self, routes: HashMap<Route, fn() -> Response>) {
        self.routes = routes
    }

    pub fn listen(self: Arc<Self>) -> Result<(), std::io::Error> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", self.port))?;

        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let server = Arc::clone(&self);

            // TODO: Implement thread pool
            thread::spawn(move || server.handle_connection(&mut stream));
        }

        Ok(())
    }
}
