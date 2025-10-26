pub enum HTTPMethod {
    GET(HTTPRequest),
    POST(HTTPRequest),
    PUT(HTTPRequest),
    DELETE(HTTPRequest),
    HEAD(HTTPRequest),
    OPTIONS(HTTPRequest),
    PATCH(HTTPRequest),
    TRACE(HTTPRequest),
    CONNECT(HTTPRequest),
}

pub struct HTTPRequest {
    pub path: String,
    pub version: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
impl HTTPRequest {
    pub fn parse(request: &str) -> HTTPMethod {
        let lines: Vec<&str> = request.split("\r\n").collect();
        let request_parts = lines[0].split(" ").collect::<Vec<&str>>();

        let req = HTTPRequest {
            path: String::from(""),
            version: String::from(""),
            headers: vec![],
            body: vec![],
        };

        match request_parts[0] {
            "GET" => HTTPMethod::GET(req),
            "POST" => HTTPMethod::POST(req),
            "PUT" => HTTPMethod::PUT(req),
            "DELETE" => HTTPMethod::DELETE(req),
            "HEAD" => HTTPMethod::HEAD(req),
            "OPTIONS" => HTTPMethod::OPTIONS(req),
            "PATCH" => HTTPMethod::PATCH(req),
            "TRACE" => HTTPMethod::TRACE(req),
            "CONNECT" => HTTPMethod::CONNECT(req),
            _ => panic!("Unsupported HTTP method"),
        }
    }
}
