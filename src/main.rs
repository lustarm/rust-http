use std::io;
use std::net;
use std::net::TcpListener;
use std::collections::HashMap;

#[derive(PartialEq)]
enum RequestType {
    GET = 0,
    POST
}

struct Context {
    t: RequestType,
}

struct Request {
    c: Context,
    w: io::BufWriter<net::TcpStream>
}

type Route = fn(Request);
struct Http {
    l: TcpListener,
    routes: HashMap<String, Route>,
}

impl Http {
    fn new(addr: &str) -> Self {
        return Http { l: (net::TcpListener::bind(addr)).unwrap(), routes: HashMap::new() }
    }

    fn add_route(mut self, path: &str, func: Route) {
        self.routes.insert(String::from(path), func);
    }

    fn parse() {

    }

    fn start(self) {
        for stream in self.l.incoming() {
            // parse then send to the according route

        }
    }
}

fn test(r: Request) {
    if r.c.t == RequestType::GET {
        println!("got get request from blah blah blah")
    }
}

fn main() -> io::Result<()>{
    let x = Http::new("0.0.0.0:80");

    x.add_route("/", test);

    return Ok(())
}
