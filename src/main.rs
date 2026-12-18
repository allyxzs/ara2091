//! CLI + local server of ARA 2091 Autonomous Art Studio Lab.
//!
//!   bin/ara2091 demo [--json] [--lang en|pt|es]
//!   bin/ara2091 curate exemplo/obras.json
//!   bin/ara2091 grafico [file.svg]
//!   bin/ara2091 serve
//!   bin/ara2091 --version
use ara2091::grafico::chart_svg;
use ara2091::json::parse_works;
use ara2091::nucleo::{assess, demo_works, summary_json, Summary};
use ara2091::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 2091 — Laboratório de Estúdio de Arte Autônoma (demo, 2026-12-18)",
        "es" => "ARA 2091 — Laboratorio de Estudio de Arte Autónomo (demo, 2026-12-18)",
        _ => "ARA 2091 — Autonomous Art Studio Lab (demo, 2026-12-18)",
    };
    println!("{}", title);
    for x in &s.ranking {
        println!(
            "- {} {:<28} overall {:>5.1} {:<24} authorship {:.1} curation {:.1} provenance-risk {:.1} label {}",
            x.work.id, x.work.title, x.overall, x.verdict, x.authorship_human,
            x.curation_score, x.provenance_risk, x.label
        );
        if !x.flags.is_empty() {
            println!("    flags: {}", x.flags.join(", "));
        }
    }
    println!(
        "{} works · mean overall {} · exhibit-ready {} · with-disclosure {} · rework {} · highest provenance risk: {}",
        s.count, s.mean_overall, s.exhibit_ready, s.exhibit_with_disclosure,
        s.rework, s.highest_provenance_risk
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:20910").expect("bind 127.0.0.1:20910");
    println!("ARA 2091 Autonomous Art Studio Lab at http://127.0.0.1:20910/ (local only)");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara2091\",\"porta\":20910}");
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_works()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/curate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_works(body).and_then(|w| assess(&w)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", ara2091::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json",
                "{\"ok\":false,\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "-v" | "version" => println!("ara2091 1.0.0"),
        "demo" => {
            let s = assess(&demo_works()).unwrap();
            if args.iter().any(|a| a == "--json") {
                println!("{}", summary_json(&s));
            } else {
                show(&s, lang);
            }
        }
        "curate" | "curadoria" => {
            let path = args.get(1).expect("usage: ara2091 curate exemplo/obras.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let works = parse_works(&raw).expect("parse works");
            let s = assess(&works).expect("assess works");
            if args.iter().any(|a| a == "--json") {
                println!("{}", summary_json(&s));
            } else {
                show(&s, lang);
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | curate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es] [--json]");
            std::process::exit(2);
        }
    }
}
