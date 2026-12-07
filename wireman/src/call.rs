use crate::features::{expand_auth_header, expand_header, placeholders};
use crate::widgets::editor::pretty_format_json;
use futures::StreamExt;
use luna_grpc::{Client, Request, Schema, TlsConfig};
use std::error::Error;
use wireman_config::{cli::Args, init_from_env};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Sends one request to a gRPC method and prints all responses as JSON.
pub async fn run(
    args: &Args,
    method_name: &str,
    data: &str,
    headers: &[String],
    address: Option<&str>,
) -> Result<()> {
    let (config, _) = init_from_env(args)?;
    let schema = Schema::from_files(config.includes(), config.files())?;
    let method = schema
        .method(method_name)
        .ok_or(format!("method {method_name} not found"))?;

    let address = address
        .map(str::to_string)
        .or(config.server.default_address.clone())
        .ok_or("no address given and no default address in the config")?;

    let mut all_headers = config.default_headers();
    for header in headers {
        let (key, value) = header
            .split_once(':')
            .ok_or(format!("header {header} is not in the form \"key: value\""))?;
        all_headers.push((key.trim().to_string(), value.trim().to_string()));
    }

    // Header commands like `$(getToken.sh)` come from the user, so they are run here.
    let all_headers: Vec<_> = all_headers
        .iter()
        .map(|(key, value)| (expand_header(key), expand_auth_header(value)))
        .collect();

    let tls = TlsConfig::from_settings(config.tls.use_native, config.tls.custom_cert.clone())?;

    let mut request = Request::from_json(method, &placeholders::fill(data))?;
    for (key, value) in &all_headers {
        request.insert_metadata(key, value)?;
    }

    let client = Client::new(&address, tls)?;
    let mut responses = client.send(request).await;
    while let Some(response) = responses.next().await {
        if let Some(message) = response?.into_message() {
            let json = message.to_json()?;
            println!("{}", pretty_format_json(&json).unwrap_or(json));
        }
    }

    Ok(())
}

/// Prints an error and its causes to stderr.
pub fn print_error(err: &(dyn Error + 'static)) {
    if let Some(luna_grpc::Error::Status(status)) = err.downcast_ref::<luna_grpc::Error>() {
        eprintln!("Error: {:?}: {}", status.code(), status.message());
        return;
    }
    eprintln!("Error: {err}");

    let mut source = err.source();
    while let Some(cause) = source {
        eprintln!("  caused by: {cause}");
        source = cause.source();
    }
}
