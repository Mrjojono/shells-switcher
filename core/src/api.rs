//! API locale versionnée. Les surfaces envoient une requête et reçoivent la
//! réponse du moteur. Une version inconnue est refusée, sans interprétation.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::net::UnixListener;
use std::path::Path;

use serde_json::{json, Value};

use crate::engine::Engine;
use crate::error::{Error, Result};

const API_VERSION: u64 = 1;
const MAX_BYTES: usize = 1024 * 1024;

pub struct ApiResponse {
    pub ok: bool,
    pub body: String,
}

pub fn handle_request(engine: &Engine, raw: &str) -> ApiResponse {
    let request: Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(err) => return failure(0, format!("requête illisible : {err}")),
    };
    let version = request.get("api_version").and_then(Value::as_u64).unwrap_or(0);
    if version != API_VERSION {
        return failure(version, format!("version d'API {version} inconnue : refus"));
    }
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
    match dispatch(engine, method, &params) {
        Ok(result) => ApiResponse {
            ok: true,
            body: json!({
                "api_version": API_VERSION,
                "ok": true,
                "result": result
            })
            .to_string(),
        },
        Err(err) => failure(API_VERSION, err.to_string()),
    }
}

fn dispatch(engine: &Engine, method: &str, params: &Value) -> Result<Value> {
    match method {
        "status" => json_ok(engine.status()?),
        "component.list" => json_ok(engine.detect()?),
        "component.inspect" => json_ok(engine.inspect_component(&required_str(params, "id")?)?),
        "profile.list" => json_ok(engine.list_profiles()?),
        "profile.create" => {
            let id = required_str(params, "id")?;
            let name = required_str(params, "name")?;
            let parent = optional_str(params, "parent");
            let path = engine.create_profile(&id, &name, parent.as_deref())?;
            Ok(json!({ "id": id, "manifest": path.display().to_string() }))
        }
        "profile.inspect" => json_ok(engine.inspect_profile(&required_str(params, "id")?)?),
        "profile.resolve" => json_ok(engine.resolve_profile(&required_str(params, "id")?)?),
        "profile.diff" => json_ok(engine.diff_profile(&required_str(params, "id")?)?),
        "profile.plan" => json_ok(engine.plan_profile(&required_str(params, "id")?)?),
        "profile.apply" => {
            if !flag(params, "approve") {
                return Err(Error::Message("approbation absente, aucun fichier modifié".into()));
            }
            let report = engine.apply_reviewed_profile(
                &required_str(params, "id")?,
                &required_str(params, "plan_id")?,
                true,
            )?;
            if report.applied {
                json_ok(report)
            } else {
                Err(Error::Message(report.reason))
            }
        }
        "snapshot.list" => json_ok(engine.list_snapshots()?),
        "snapshot.restore" => {
            let report = engine.restore_snapshot(&required_str(params, "transaction_id")?)?;
            if report.applied {
                json_ok(report)
            } else {
                Err(Error::Message(report.reason))
            }
        }
        "import" => json_ok(engine.import_source(&required_str(params, "source")?)?),
        "import.review" => json_ok(engine.import_review()?),
        "import.accept" => {
            let report = engine.import_accept(
                &required_str(params, "id")?,
                &required_str(params, "name")?,
                flag(params, "approve"),
            )?;
            if report.created {
                json_ok(report)
            } else {
                Err(Error::Message(report.reason))
            }
        }
        "export" => {
            let destination = required_str(params, "to")?;
            json_ok(engine.export_profile(
                &required_str(params, "id")?,
                Path::new(&destination),
                flag(params, "git"),
            )?)
        }
        "theme.list" => json_ok(engine.list_themes()?),
        "theme.plan" => {
            let (plan, _) = engine.plan_theme(
                &required_str(params, "profile")?,
                &required_str(params, "theme")?,
            )?;
            json_ok(plan)
        }
        "theme.apply" => {
            if !flag(params, "approve") {
                return Err(Error::Message("approbation absente, aucun fichier modifié".into()));
            }
            json_ok(engine.apply_reviewed_theme(
                &required_str(params, "profile")?,
                &required_str(params, "theme")?,
                Some(&required_str(params, "plan_id")?),
            )?)
        }
        "preset.list" => json_ok(engine.list_presets()?),
        "preset.apply" => json_ok(engine.apply_preset(
            &required_str(params, "profile")?,
            &required_str(params, "preset")?,
        )?),
        "preset.save" => json_ok(engine.save_preset(
            &required_str(params, "profile")?,
            &required_str(params, "component")?,
            &required_str(params, "id")?,
            &required_str(params, "name")?,
        )?),
        "studio.open" => json_ok(engine.open_studio(
            &required_str(params, "profile")?,
            &required_str(params, "component")?,
        )?),
        "context.list" => json_ok(engine.list_contexts()?),
        "context.create" => json_ok(engine.create_context(
            &required_str(params, "id")?,
            &required_str(params, "name")?,
            &required_str(params, "profile")?,
            optional_str(params, "theme").unwrap_or_default().as_str(),
        )?),
        "context.use" => json_ok(engine.use_context(&required_str(params, "id")?)?),
        "dependency.report" => json_ok(engine.dependency_report(&required_str(params, "id")?)?),
        "key.list" => json_ok(engine.key_report()?),
        "pull.review" => json_ok(engine.pull_review(&required_str(params, "id")?)?),
        "pull.accept" => {
            let report = engine.pull_accept(&required_str(params, "id")?, flag(params, "approve"))?;
            if !report.updated && (!flag(params, "approve") || report.conflicts > 0) {
                return Err(Error::Message(report.active_note));
            }
            json_ok(report)
        }
        "sync.push" => {
            let report = engine.push_profile(
                &required_str(params, "id")?,
                &required_str(params, "remote")?,
                flag(params, "approve"),
            )?;
            if !report.pushed {
                return Err(Error::Message(report.detail));
            }
            json_ok(report)
        }
        "catalog.list" => json_ok(engine.catalog_list(optional_str(params, "query").as_deref())?),
        "catalog.import" => json_ok(engine.catalog_import(&required_str(params, "id")?)?),
        "desktop_shell.list" => json_ok(engine.list_desktop_shells()?),
        "desktop_shell.install" => json_ok(engine.install_desktop_shell(
            &required_str(params, "id")?,
            &required_str(params, "url")?,
            flag(params, "approve"),
        )?),
        "desktop_shell.use" => {
            let restart = params.get("restart").and_then(Value::as_bool).unwrap_or(true);
            let report = engine.switch_desktop_shell(
                &required_str(params, "id")?,
                flag(params, "approve"),
                restart,
            )?;
            if report.applied {
                json_ok(report)
            } else {
                Err(Error::Message(report.reason))
            }
        }
        "" => Err(Error::Message("méthode absente".into())),
        other => Err(Error::Message(format!("méthode inconnue : {other}"))),
    }
}

pub fn serve_unix(engine: &Engine, socket: &Path) -> Result<()> {
    if let Some(parent) = socket.parent() {
        fs::create_dir_all(parent)?;
    }
    if socket.exists() {
        fs::remove_file(socket)?;
    }
    let listener = UnixListener::bind(socket)?;
    eprintln!("api : {}", socket.display());
    for incoming in listener.incoming() {
        let mut stream = incoming?;
        let mut buffer = Vec::new();
        let mut byte = [0u8; 1];
        while buffer.len() < MAX_BYTES {
            let read = stream.read(&mut byte)?;
            if read == 0 || byte[0] == b'\n' {
                break;
            }
            buffer.push(byte[0]);
        }
        let raw = String::from_utf8_lossy(&buffer);
        let response = handle_request(engine, raw.trim());
        stream.write_all(response.body.as_bytes())?;
        stream.write_all(b"\n")?;
    }
    Ok(())
}

pub fn serve_ui(engine: &Engine, port: u16) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let bound = listener.local_addr()?;
    println!("interface : http://{bound}/");
    for incoming in listener.incoming() {
        let mut stream = incoming?;
        if let Err(err) = respond_http(engine, &mut stream) {
            let _ = stream.write_all(http_response(500, "text/plain; charset=utf-8", err.to_string().as_bytes()).as_bytes());
        }
    }
    Ok(())
}

fn respond_http(engine: &Engine, stream: &mut std::net::TcpStream) -> Result<()> {
    let mut header = Vec::new();
    let mut byte = [0u8; 1];
    while header.len() < MAX_BYTES {
        let read = stream.read(&mut byte)?;
        if read == 0 {
            break;
        }
        header.push(byte[0]);
        if header.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let text = String::from_utf8_lossy(&header);
    let mut lines = text.lines();
    let request = lines.next().unwrap_or("");
    let mut length = 0usize;
    let mut host = "";
    let mut origin = None;
    let mut is_json = false;
    for line in lines {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        match key.to_ascii_lowercase().as_str() {
            "content-length" => length = value.parse().unwrap_or(0),
            "host" => host = value,
            "origin" => origin = Some(value),
            "content-type" => is_json = value.split(';').next() == Some("application/json"),
            _ => {}
        }
    }
    // The UI can install and run code. Only accept local, same-origin JSON requests.
    let port = stream.local_addr()?.port();
    if request.starts_with("POST /api ") && (!is_json
        || (host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}"))
        || origin.is_some_and(|value| value != format!("http://{host}")))
    {
        stream.write_all(http_response(403, "text/plain", b"origine ou format refuse").as_bytes())?;
        return Ok(());
    }
    if length > MAX_BYTES {
        stream.write_all(http_response(413, "text/plain; charset=utf-8", b"requete trop grande").as_bytes())?;
        return Ok(());
    }
    let mut body = vec![0u8; length];
    if length > 0 {
        stream.read_exact(&mut body)?;
    }
    let (status, content_type, payload) = if request.starts_with("GET / ") || request.starts_with("GET /index.html ") {
        (200, "text/html; charset=utf-8", UI_HTML.as_bytes().to_vec())
    } else if request.starts_with("POST /api ") {
        let response = handle_request(engine, &String::from_utf8_lossy(&body));
        (200, "application/json; charset=utf-8", response.body.into_bytes())
    } else {
        (404, "text/plain; charset=utf-8", b"introuvable".to_vec())
    };
    stream.write_all(http_response(status, content_type, &payload).as_bytes())?;
    Ok(())
}

fn http_response(status: u16, content_type: &str, body: &[u8]) -> String {
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    format!(
        "HTTP/1.1 {status} {reason}\r\nX-Frame-Options: DENY\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    ) + &String::from_utf8_lossy(body)
}

fn failure(version: u64, error: String) -> ApiResponse {
    ApiResponse {
        ok: false,
        body: json!({
            "api_version": version,
            "ok": false,
            "error": error
        })
        .to_string(),
    }
}

fn json_ok<T: serde::Serialize>(value: T) -> Result<Value> {
    serde_json::to_value(value).map_err(|err| Error::Message(err.to_string()))
}

fn required_str(params: &Value, key: &str) -> Result<String> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| Error::Message(format!("paramètre {key} manquant")))
}

fn optional_str(params: &Value, key: &str) -> Option<String> {
    params.get(key).and_then(Value::as_str).map(str::to_string)
}

fn flag(params: &Value, key: &str) -> bool {
    params.get(key).and_then(Value::as_bool).unwrap_or(false)
}

const UI_HTML: &str = include_str!("../../surfaces/gui/index.html");
