use ara1687::{compute, grafico_svg, resultado_json, AGENTE, COR, KIND, NOME, PADRAO, PAGINA_HTML, PORTA};
use std::io::{Read, Write};
use std::net::TcpListener;

fn num(body: &str, key: &str) -> f64 {
    let pat = format!("\"{}\":", key);
    if let Some(i) = body.find(&pat) {
        let rest = &body[i + pat.len()..];
        let s: String = rest.chars().skip_while(|c| c.is_whitespace())
            .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+')).collect();
        return s.parse().unwrap_or(0.0);
    }
    0.0
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind");
    println!("ara1687 at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let first = req.lines().next().unwrap_or("").to_string();
            if first.starts_with("GET / ") { respond(&mut s, "200 OK", "text/html; charset=utf-8", PAGINA_HTML); }
            else if first.starts_with("GET /api/health") {
                respond(&mut s, "200 OK", "application/json",
                    &format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENTE, PORTA)); }
            else if first.starts_with("GET /api/demo") {
                respond(&mut s, "200 OK", "application/json", &resultado_json(PADRAO[0], PADRAO[1], PADRAO[2])); }
            else if first.starts_with("POST /api/calc") {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                respond(&mut s, "200 OK", "application/json",
                    &resultado_json(num(body, "x"), num(body, "y"), num(body, "z"))); }
            else { respond(&mut s, "404 Not Found", "text/plain", "not found"); }
        }
    }
}
fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut i = 0;
    while i < raw.len() { if raw[i] == "--lang" { i += 2; } else { args.push(raw[i].clone()); i += 1; } }
    if args.is_empty() { println!("usage: ara1687 demo|calc <file>|grafico [path]|serve|--version"); return; }
    match args[0].as_str() {
        "--version" | "version" => println!("ara1687 1.0.0"),
        "demo" => println!("{}", resultado_json(PADRAO[0], PADRAO[1], PADRAO[2])),
        "calc" => { let body = std::fs::read_to_string(&args[1]).expect("read exemplo");
            println!("{}", resultado_json(num(&body, "x"), num(&body, "y"), num(&body, "z"))); }
        "grafico" => { let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, grafico_svg(NOME, COR, KIND, PADRAO)).expect("write grafico");
            println!("wrote {}", out); }
        "serve" => serve(),
        _ => { eprintln!("unknown command"); std::process::exit(2); }
    }
    let _ = compute(KIND, 0.0, 0.0, 0.0);
}
