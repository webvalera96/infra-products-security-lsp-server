use std::error::Error;

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use crossbeam_channel::SendError;
use lsp_server::{Connection, Message, Request as ServerRequest};
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::notification::{DidCloseTextDocument, Notification as _};
use lsp_types::{
    Diagnostic, DiagnosticSeverity, DidChangeTextDocumentParams, DidOpenTextDocumentParams,
    InitializeParams, Position, PublishDiagnosticsParams, Range, ServerCapabilities,
    TextDocumentSyncCapability, TextDocumentSyncKind, TextDocumentSyncOptions, Url,
    notification::{DidChangeTextDocument, DidOpenTextDocument, PublishDiagnostics},
};

use std::str::FromStr;
mod cmd;
use clap::Parser;
use cmd::cli::Cli;

fn main() -> Result<(), Box<dyn Error + Sync + Send>> {
    env_logger::init();

    let cli = Cli::parse();

    let connection: Connection;
    if cli.stdio {
        // when in stdio mode, we must write to stderr
        log::error!("starting lsp server in stdio mode");
        (connection, _) = Connection::stdio();
    } else {
        let host = cli.host.unwrap_or(String::from("127.0.0.1"));
        let port = cli.port.unwrap_or(String::from("9090"));

        log::info!("starting lsp server in network mode");

        let ipv4addr =
            IpAddr::from_str(host.as_str()).unwrap_or(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
        let port = port.parse().unwrap_or(9090);

        let socket = SocketAddr::new(ipv4addr, port);

        (connection, _) = Connection::listen(socket)?;
    }
    let capabilities = ServerCapabilities {
        text_document_sync: Some(TextDocumentSyncCapability::Options(
            TextDocumentSyncOptions {
                open_close: Some(true),
                change: Some(TextDocumentSyncKind::FULL),
                ..Default::default()
            },
        )),
        ..Default::default()
    };

    let init_value = serde_json::json!(capabilities);

    let init_params = connection.initialize(init_value)?;
    main_loop(&connection, init_params)?;
    if cli.stdio {
        log::error!("shutting down lsp server");
    } else {
        log::info!("shutting down lsp server");
    }
    Ok(())
}

fn main_loop(
    connection: &Connection,
    params: serde_json::Value,
) -> Result<(), Box<dyn Error + Sync + Send>> {
    let _init: InitializeParams = serde_json::from_value(params)?;

    // store documents from editor for processing
    let mut docs: HashMap<Url, String> = HashMap::new();

    for msg in &connection.receiver {
        match msg {
            Message::Request(req) => {
                if connection.handle_shutdown(&req)? {
                    break;
                }

                handle_request(&req);
            }

            Message::Notification(not) => {
                if let Err(err) = handle_notification(connection, &not, &mut docs) {
                    log::error!(
                        "[lsp] notification {} failed: {err}",
                        not.method.to_string()
                    )
                }
            }

            Message::Response(resp) => log::error!("[lsp] response: {resp:?}"),
        }
    }
    Ok(())
}

fn handle_request(req: &ServerRequest) {
    log::error!("[lsp] unsupported method: {}", req.method.as_str());
}

fn handle_notification(
    conn: &Connection,
    not: &lsp_server::Notification,
    docs: &mut HashMap<Url, String>,
) -> Result<(), String> {
    match not.method.as_str() {
        DidOpenTextDocument::METHOD => {
            log::info!("did open text document");

            if let Ok(p) = serde_json::from_value::<DidOpenTextDocumentParams>(not.params.clone()) {
                let uri = p.text_document.uri;
                docs.insert(uri.clone(), p.text_document.text);
                if let Err(message) = publish_dummy_diag(conn, &uri) {
                    return Err(message.to_string());
                }
            }
        }

        DidChangeTextDocument::METHOD => {
            if let Ok(p) = serde_json::from_value::<DidChangeTextDocumentParams>(not.params.clone())
            {
                if let Some(change) = p.content_changes.into_iter().next() {
                    let uri = p.text_document.uri;
                    docs.insert(uri.clone(), change.text);
                    if let Err(message) = publish_dummy_diag(conn, &uri) {
                        return Err(message.to_string());
                    }
                }
            }
        }

        DidCloseTextDocument::METHOD => {
            if let Ok(p) = serde_json::from_value::<DidCloseTextDocumentParams>(not.params.clone())
            {
                let uri = p.text_document.uri;
                docs.remove(&uri);
                if let Err(message) = publish_dummy_diag(conn, &uri) {
                    return Err(message.to_string());
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn publish_dummy_diag(conn: &Connection, uri: &Url) -> Result<(), SendError<Message>> {
    let diag = Diagnostic {
        range: Range::new(Position::new(0, 0), Position::new(0, 1)),
        severity: Some(DiagnosticSeverity::INFORMATION),
        code: None,
        code_description: None,
        source: Some("minimal_lsp".into()),
        message: "dummy diagnostic".into(),
        related_information: None,
        tags: None,
        data: None,
    };
    let params = PublishDiagnosticsParams {
        uri: uri.clone(),
        diagnostics: vec![diag],
        version: None,
    };
    conn.sender
        .send(Message::Notification(lsp_server::Notification::new(
            PublishDiagnostics::METHOD.to_owned(),
            params,
        )))?;
    Ok(())
}
