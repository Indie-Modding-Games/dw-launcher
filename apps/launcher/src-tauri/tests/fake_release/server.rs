use super::*;

pub(super) type Routes = Arc<Mutex<HashMap<String, Vec<u8>>>>;

/// A route whose body starts with this answers a 302 to the rest of the body.
pub(super) const REDIRECT: &[u8] = b"redirect:";

/// A request as the fake servers read it: its path and its head (the request line and the headers).
struct Request {
    path: String,
    head: String,
}

enum Reply {
    Body(Vec<u8>),
    Redirect(String),
    Status(&'static str),
}

fn read_request(stream: &std::net::TcpStream) -> Request {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut head = String::new();
    reader.read_line(&mut head).unwrap();
    let path = head.split(' ').nth(1).unwrap_or("/").to_string();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
            break;
        }
        head.push_str(&line);
    }
    Request { path, head }
}

fn write_reply(mut stream: std::net::TcpStream, reply: Reply) {
    let (status, location, body) = match reply {
        Reply::Body(body) => ("200 OK", String::new(), body),
        Reply::Redirect(location) => ("302 Found", format!("Location: {location}\r\n"), Vec::new()),
        Reply::Status(status) => (status, String::new(), Vec::new()),
    };
    write!(stream, "HTTP/1.1 {status}\r\n{location}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
    stream.write_all(&body).unwrap();
}

/// Answers each connection on its own thread with what `answer` says of its request. Returns the port.
fn listen(answer: impl Fn(Request) -> Reply + Send + Sync + 'static) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let answer = Arc::new(answer);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let answer = answer.clone();
            std::thread::spawn(move || {
                let request = read_request(&stream);
                write_reply(stream, answer(request));
            });
        }
    });
    port
}

/// Serves the routes to requests that carry the key, and 404 to the others. Returns the base URL.
pub(super) fn serve(routes: Routes) -> String {
    let port = listen(move |request| {
        let bearer = format!("Bearer {KEY}");
        let authorized = request.head.lines().skip(1).any(|line| line.to_ascii_lowercase().starts_with("authorization:") && line.contains(&bearer));
        match routes.lock().unwrap().get(&request.path).cloned().filter(|_| authorized) {
            Some(body) if body.starts_with(REDIRECT) => Reply::Redirect(String::from_utf8_lossy(&body[REDIRECT.len()..]).to_string()),
            Some(body) => Reply::Body(body),
            None => Reply::Status("404 Not Found"),
        }
    });
    format!("http://127.0.0.1:{port}")
}

/// A storage host like the one GitHub's downloads redirect to: serves its files to anyone, answers
/// 400 to a request that carries an Authorization header (as the real one does), and records
/// every request's headers. Returns its base URL, on "localhost" (another host than 127.0.0.1).
pub(super) fn serve_storage(files: Routes, seen: Arc<Mutex<Vec<String>>>) -> String {
    let port = listen(move |request| {
        seen.lock().unwrap().push(request.head.clone());
        if request.head.to_ascii_lowercase().contains("\nauthorization:") {
            return Reply::Status("400 Bad Request");
        }
        match files.lock().unwrap().get(&request.path).cloned() {
            Some(body) => Reply::Body(body),
            None => Reply::Status("404 Not Found"),
        }
    });
    format!("http://localhost:{port}")
}

/// A program the test starts, stopped when the test ends (even when it fails).
pub(super) struct Child(pub(super) std::process::Child);

impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(super) fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

pub(super) fn wait_for(port: u16) {
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("nothing listens on {port} after 10 s");
}

pub(super) fn has(program: &str) -> bool {
    std::process::Command::new(program).arg("--version").output().is_ok_and(|o| o.status.success())
}

