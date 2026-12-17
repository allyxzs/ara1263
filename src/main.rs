
use ara1263::nucleo::{demo, grafico_svg, parse_input, result_json, Result_};
use ara1263::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
const PORT: u16 = 12630;
fn report(r: &Result_) -> String {
    let mut s = format!("ARA 1263 Commercial Contract Assistant — demo (fictional contracts) (2026-12-17)\nContracts: {} · Monthly exposure: {:.0} · Urgent: {} · Tasks: {}\n\n",
        r.items.len(), r.monthly_exposure, r.urgent, r.tasks.len());
    for i in &r.items { s += &format!("  {:<18} urgency {:>5}  {:<9} {}\n", i.name, i.score, i.status, i.detail); }
    s += "\nTasks:\n";
    for t in &r.tasks { s += &format!("  - {}\n", t); }
    s
}
fn respond(stream: &mut std::net::TcpStream, code: u16, ct: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ct, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:12630");
    println!("ARA 1263 at http://127.0.0.1:{}/", PORT);
    for stream in listener.incoming() {
        if let Ok(mut stream) = stream {
            let mut buf = vec![0u8; 65536];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("/");
            match (method, path) {
                ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
                ("GET", "/api/health") => respond(&mut stream, 200, "application/json", "{\"ok\":true,\"agente\":\"ara1263\",\"porta\":12630}"),
                ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &result_json(&demo())),
                ("POST", "/api/analyze") => {
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                    match parse_input(body) {
                        Ok(r) => respond(&mut stream, 200, "application/json", &result_json(&r)),
                        Err(e) => respond(&mut stream, 400, "application/json",
                            &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
                    }
                }
                _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
            }
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => print!("{}", report(&demo())),
        Some("--version") => println!("ara1263 1.0.0"),
        Some("grafico") => {
            let svg = grafico_svg();
            if let Some(p) = args.get(1) { std::fs::write(p, svg).expect("write grafico"); }
            else { print!("{}", svg); }
        }
        Some("analyze") => {
            let Some(p) = args.get(1) else { eprintln!("usage: ara1263 analyze <contracts.json> [--json]"); std::process::exit(2); };
            let text = std::fs::read_to_string(p).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1); });
            match parse_input(&text) {
                Ok(r) => {
                    if args.iter().any(|x| x == "--json") { println!("{}", result_json(&r)); }
                    else { print!("{}", report(&r)); }
                }
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); }
            }
        }
        Some("serve") => serve(),
        Some(other) => { eprintln!("unknown command: {}", other); std::process::exit(2); }
    }
}
