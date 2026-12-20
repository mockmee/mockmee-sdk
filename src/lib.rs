use std::{io::Read, time::Duration};

pub use mockmee_receipt::{MAX_RECEIPT_BYTES, Receipt, verify};
pub use mockmee_zcash::{PaymentRequest, parse_testnet_invoice};
use reqwest::{Url, blocking::Client, redirect::Policy};

pub struct MockmeeClient {
    base: Url,
    http: Client,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("expected an HTTP loopback or HTTPS API origin without credentials")]
    Origin,
    #[error("invalid order ID or bearer token")]
    InvalidOrder,
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Verification(#[from] mockmee_receipt::Error),
}

impl MockmeeClient {
    pub fn new(origin: &str) -> Result<Self, Error> {
        let base = Url::parse(origin).map_err(|_| Error::Origin)?;
        let loopback = matches!(base.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"));
        if base.host_str().is_none()
            || (base.scheme() != "https" && !(base.scheme() == "http" && loopback))
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
            || base.path() != "/"
        {
            return Err(Error::Origin);
        }
        let http = Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(Policy::none())
            .build()?;
        Ok(Self { base, http })
    }

    /// Downloads an order's receipt and checks it before returning the JSON.
    pub fn fetch_receipt(
        &self,
        order_id: &str,
        bearer_token: &str,
        trusted_public_key: &str,
    ) -> Result<Vec<u8>, Error> {
        if hex::decode_to_slice(order_id, &mut [0; 16]).is_err()
            || hex::decode_to_slice(bearer_token, &mut [0; 32]).is_err()
        {
            return Err(Error::InvalidOrder);
        }
        let endpoint = self
            .base
            .join(&format!("/v1/receipts/{order_id}"))
            .map_err(|_| Error::Origin)?;
        let response = self
            .http
            .get(endpoint)
            .bearer_auth(bearer_token)
            .send()?
            .error_for_status()?;
        let mut bytes = Vec::new();
        response
            .take((MAX_RECEIPT_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        verify(&bytes, trusted_public_key)?;
        Ok(bytes)
    }
}
