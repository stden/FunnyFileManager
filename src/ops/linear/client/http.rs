//! Transport policy for personal API keys. Never forward a key through a redirect.

use reqwest::{
    blocking::{Client, ClientBuilder},
    redirect::Policy,
};
use std::time::Duration;

pub(super) fn client(builder: ClientBuilder) -> Result<Client, String> {
    builder
        .https_only(true)
        .redirect(Policy::none())
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|_error| "Could not start Linear client".to_owned())
}
