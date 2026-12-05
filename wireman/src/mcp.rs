use crate::features::{expand_auth_header, wireman_call};
use luna_grpc::{MethodDescriptor, Schema, TlsConfig};
use luna_grpc_mcp::Options;
use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
    sync::Arc,
};
use wireman_config::Config;

/// Runs the MCP server with the protos, address, TLS settings and headers of the config.
pub async fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let schema = Schema::from_files(config.includes(), config.files())?;
    let tls = TlsConfig::from_settings(config.tls.use_native, config.tls.custom_cert.clone())?;

    // Only the headers from the config may run commands like `$(getToken.sh)`.
    let default_headers = config.default_headers();
    let headers = move || {
        default_headers
            .iter()
            .map(|(key, value)| (key.clone(), expand_auth_header(value)))
            .collect()
    };

    // The command keeps commands like `$(getToken.sh)`, so whoever runs it uses their own token.
    let default_headers = config.default_headers();
    let command = move |method: &MethodDescriptor,
                        request: &str,
                        headers: &BTreeMap<String, String>,
                        address: &str| {
        let mut all_headers: HashMap<String, String> = default_headers.iter().cloned().collect();
        all_headers.extend(headers.clone());
        wireman_call(method, request, &all_headers, address)
    };

    let mut options = Options::new(schema);
    options.address = config.server.default_address.clone();
    options.tls = tls;
    options.headers = Some(Arc::new(headers));
    options.command = Some(Arc::new(command));

    luna_grpc_mcp::run(options).await
}
