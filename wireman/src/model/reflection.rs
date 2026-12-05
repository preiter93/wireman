#![allow(clippy::module_name_repetitions)]
use super::headers::HeadersModel;
use super::SelectionModel;
use crate::events::InternalStreamData;
use luna_grpc::{Client, Metadata, Schema, TlsConfig};
use std::cell::RefCell;
use std::rc::Rc;
use tokio::sync::mpsc::Sender;

#[derive(Clone)]
pub struct ReflectionModel {
    /// A reference to the headers model
    pub headers: Rc<RefCell<HeadersModel>>,
    /// A reference to the selection model
    pub selection: Rc<RefCell<SelectionModel>>,
    /// Dispatch a reflection event
    pub dispatch_reflection: bool,
    /// An error that occurred during reflection
    pub error: Option<String>,
}

impl ReflectionModel {
    /// Instantiates a [`ReflectionModel`].
    pub fn new(headers: Rc<RefCell<HeadersModel>>, selection: Rc<RefCell<SelectionModel>>) -> Self {
        Self {
            headers,
            selection,
            dispatch_reflection: false,
            error: None,
        }
    }

    pub fn dispatch_reflection(&mut self) {
        self.dispatch_reflection = true;
    }

    pub fn handle_reflection(&mut self, sx: Sender<InternalStreamData>) {
        let request = self.build_request();
        self.dispatch_reflection = false;
        tokio::spawn(async move {
            let result = match request {
                Ok((client, metadata)) => Schema::from_reflection(&client, &metadata).await,
                Err(err) => Err(err),
            };
            let event = match result {
                Ok(desc) => InternalStreamData::Reflection(Ok(desc)),
                Err(err) => {
                    InternalStreamData::Reflection(Err(format!("Server reflection failed: {err}")))
                }
            };
            let _ = sx.send(event).await;
        });
    }

    // Builds the client and metadata of the reflection request
    pub fn build_request(&mut self) -> luna_grpc::Result<(Client, Metadata)> {
        let headers = self.headers.borrow();

        // Client
        let tls = &self.selection.borrow().config.tls;
        let tls = TlsConfig::from_settings(tls.use_native, tls.custom_cert.clone())?;
        let client = Client::new(&headers.address(), tls)?;

        // Metadata
        let mut metadata = Metadata::new();
        for (key, val) in headers.auth_headers_expanded() {
            if !key.is_empty() {
                let _ = metadata.insert_ascii(&key, &val);
            }
        }

        Ok((client, metadata))
    }
}
