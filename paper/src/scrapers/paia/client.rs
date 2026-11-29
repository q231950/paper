use std::time::Duration;

use reqwest::{
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    Client, ClientBuilder, Response, Url,
};
use serde::de::DeserializeOwned;

use crate::{configuration::Configuration, error::PaperError};

use super::dto::{
    PaiaErrorResponse, PaiaFees, PaiaItems, PaiaLogin, PaiaPatron, PaiaRenewRequest,
    PaiaRenewRequestItem,
};

/// The scopes BTLB needs. The DE-18 server grants these names (plural `read_items`/`write_items`).
const SCOPE: &str = "read_patron read_items write_items read_fees";

/// Why a PAIA request failed
#[derive(Debug, PartialEq)]
pub(crate) enum PaiaFailure {
    /// `invalid_grant`: the access token was missing, invalid or expired
    InvalidGrant(String),
    /// `access_denied`: wrong username or password at login, or no access to a resource
    AccessDenied(String),
    /// any other error
    Other(PaperError),
}

impl From<PaiaFailure> for PaperError {
    fn from(failure: PaiaFailure) -> Self {
        match failure {
            PaiaFailure::InvalidGrant(message) | PaiaFailure::AccessDenied(message) => {
                PaperError::ErrorWithMessage(message)
            }
            PaiaFailure::Other(error) => error,
        }
    }
}

impl From<reqwest::Error> for PaiaFailure {
    fn from(error: reqwest::Error) -> Self {
        PaiaFailure::Other(error.into())
    }
}

impl From<PaiaErrorResponse> for PaiaFailure {
    fn from(response: PaiaErrorResponse) -> Self {
        let message = response
            .error_description
            .clone()
            .filter(|description| !description.is_empty())
            .unwrap_or_else(|| response.error.clone());

        match response.error.as_str() {
            "invalid_grant" => PaiaFailure::InvalidGrant(message),
            "access_denied" => PaiaFailure::AccessDenied(message),
            _ => PaiaFailure::Other(PaperError::ErrorWithMessage(message)),
        }
    }
}

/// Turns the HTTP status and body of a PAIA response into `T` or a `PaiaFailure`.
///
/// PAIA reports errors as `{ "error": ..., "error_description": ... }`, so a body with a top-level
/// `error` is a failure whatever the status code.
pub(crate) fn parse_response<T: DeserializeOwned>(status: u16, body: &str) -> Result<T, PaiaFailure> {
    if let Ok(error) = serde_json::from_str::<PaiaErrorResponse>(body) {
        return Err(error.into());
    }

    if !(200..300).contains(&status) {
        return Err(PaiaFailure::Other(PaperError::ErrorWithMessage(format!(
            "PAIA request failed with HTTP status {}",
            status
        ))));
    }

    serde_json::from_str(body)
        .map_err(|error| PaiaFailure::Other(PaperError::ParserError(error.to_string())))
}

/// Plain PAIA requests, one per endpoint
pub(crate) struct PaiaClient {
    client: Client,
    base_url: String,
}

impl PaiaClient {
    pub(crate) fn new(base_url: String) -> Result<Self, PaperError> {
        let client = ClientBuilder::new()
            .timeout(Duration::from_secs(30))
            .build()?;

        Ok(PaiaClient {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    /// `POST auth/login` with the password grant
    pub(crate) async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<PaiaLogin, PaiaFailure> {
        let response = self
            .client
            .post(format!("{}/auth/login", self.base_url))
            .header(ACCEPT, "application/json")
            .form(&[
                ("grant_type", "password"),
                ("username", username),
                ("password", password),
                ("scope", SCOPE),
            ])
            .send()
            .await?;

        Self::read(response).await
    }

    /// `GET core/{patron}` or `GET core/{patron}/{endpoint}`
    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        access_token: &str,
        patron: &str,
        endpoint: Option<&str>,
    ) -> Result<T, PaiaFailure> {
        let url = self.core_url(patron, endpoint).map_err(PaiaFailure::Other)?;
        let response = self
            .client
            .get(url)
            .header(ACCEPT, "application/json")
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .send()
            .await?;

        Self::read(response).await
    }

    /// `POST core/{patron}/renew` for a single item URI
    pub(crate) async fn renew(
        &self,
        access_token: &str,
        patron: &str,
        item_uri: &str,
    ) -> Result<PaiaItems, PaiaFailure> {
        let url = self
            .core_url(patron, Some("renew"))
            .map_err(PaiaFailure::Other)?;
        let body = serde_json::to_string(&PaiaRenewRequest {
            doc: vec![PaiaRenewRequestItem {
                item: item_uri.to_string(),
            }],
        })
        .map_err(|error| PaiaFailure::Other(PaperError::ParserError(error.to_string())))?;

        let response = self
            .client
            .post(url)
            .header(ACCEPT, "application/json")
            .header(CONTENT_TYPE, "application/json")
            .header(AUTHORIZATION, format!("Bearer {}", access_token))
            .body(body)
            .send()
            .await?;

        Self::read(response).await
    }

    /// `{base_url}/core/{patron}[/{endpoint}]`, the patron id is URI-escaped
    pub(crate) fn core_url(&self, patron: &str, endpoint: Option<&str>) -> Result<Url, PaperError> {
        let mut url = Url::parse(&format!("{}/core/", self.base_url))
            .map_err(|_| PaperError::ErrorParsingUrl)?;
        {
            let mut segments = url
                .path_segments_mut()
                .map_err(|_| PaperError::ErrorParsingUrl)?;
            segments.pop_if_empty().push(patron);
            if let Some(endpoint) = endpoint {
                segments.push(endpoint);
            }
        }
        Ok(url)
    }

    async fn read<T: DeserializeOwned>(response: Response) -> Result<T, PaiaFailure> {
        let status = response.status().as_u16();
        let body = response.text().await?;
        parse_response(status, &body)
    }
}

/// A signed in patron. Requests that fail with `invalid_grant` sign in again once and are retried.
pub(crate) struct PaiaSession {
    client: PaiaClient,
    username: String,
    password: String,
    access_token: String,
    pub(crate) patron: String,
}

impl PaiaSession {
    /// Signs in with the username and password of the configuration.
    /// Wrong credentials are `PaperError::IncorrectCredentials`.
    pub(crate) async fn sign_in(configuration: &Configuration) -> Result<Self, PaperError> {
        let (username, password) = credentials(configuration)?;
        let client = PaiaClient::new(configuration.api_configuration.base_url())?;
        let login = client
            .login(&username, &password)
            .await
            .map_err(login_error)?;

        Ok(PaiaSession {
            client,
            username,
            password,
            access_token: login.access_token,
            patron: login.patron,
        })
    }

    pub(crate) async fn patron(&mut self) -> Result<PaiaPatron, PaperError> {
        self.get(None).await
    }

    pub(crate) async fn items(&mut self) -> Result<PaiaItems, PaperError> {
        self.get(Some("items")).await
    }

    pub(crate) async fn fees(&mut self) -> Result<PaiaFees, PaperError> {
        self.get(Some("fees")).await
    }

    pub(crate) async fn renew(&mut self, item_uri: &str) -> Result<PaiaItems, PaperError> {
        match self
            .client
            .renew(&self.access_token, &self.patron, item_uri)
            .await
        {
            Err(PaiaFailure::InvalidGrant(_)) => {
                self.sign_in_again().await?;
                Ok(self
                    .client
                    .renew(&self.access_token, &self.patron, item_uri)
                    .await?)
            }
            result => Ok(result?),
        }
    }

    async fn get<T: DeserializeOwned>(&mut self, endpoint: Option<&str>) -> Result<T, PaperError> {
        match self
            .client
            .get(&self.access_token, &self.patron, endpoint)
            .await
        {
            Err(PaiaFailure::InvalidGrant(_)) => {
                self.sign_in_again().await?;
                Ok(self
                    .client
                    .get(&self.access_token, &self.patron, endpoint)
                    .await?)
            }
            result => Ok(result?),
        }
    }

    async fn sign_in_again(&mut self) -> Result<(), PaperError> {
        let login = self
            .client
            .login(&self.username, &self.password)
            .await
            .map_err(login_error)?;
        self.access_token = login.access_token;
        self.patron = login.patron;
        Ok(())
    }
}

/// Wrong credentials at login are `access_denied` (observed on DE-1 and DE-18); OAuth servers
/// may also answer `invalid_grant` for a wrong password.
fn login_error(failure: PaiaFailure) -> PaperError {
    match failure {
        PaiaFailure::AccessDenied(_) | PaiaFailure::InvalidGrant(_) => {
            PaperError::IncorrectCredentials
        }
        other => other.into(),
    }
}

/// The username and password to sign in with. The username is formatted with the library's
/// `account_id_format`, if it has one, so that accounts keep the number of the library card the
/// patron entered, and accounts added before a library got its format sign in, too.
fn credentials(configuration: &Configuration) -> Result<(String, String), PaperError> {
    let username = configuration
        .username
        .as_deref()
        .map(|username| configuration.api_configuration.account_id(username));

    match (username, &configuration.password) {
        (Some(username), Some(password)) if !username.is_empty() && !password.is_empty() => {
            Ok((username, password.clone()))
        }
        _ => Err(PaperError::CredentialsBadInput),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::scrapers::paia::test_server::serve;
    use crate::model::{AccountIdFormat, API};

    fn fixture(path: &str) -> String {
        fs::read_to_string(format!("src/fixtures/paia/{}", path))
            .expect("Something went wrong reading the file")
    }

    fn configuration(base_url: &str) -> Configuration {
        Configuration {
            username: Some("00180000001".to_string()),
            password: Some("secret".to_string()),
            api_configuration: API::Paia {
                base_url: base_url.to_string(),
                account_id_format: None,
            },
        }
    }

    fn berlin_configuration(base_url: &str, username: &str) -> Configuration {
        Configuration {
            username: Some(username.to_string()),
            password: Some("secret".to_string()),
            api_configuration: API::Paia {
                base_url: base_url.to_string(),
                account_id_format: Some(AccountIdFormat::StaatsbibliothekBerlin),
            },
        }
    }

    #[test]
    fn test_parse_login() {
        let login: PaiaLogin = parse_response(200, &fixture("login/login.json")).unwrap();

        assert_eq!(login.access_token, "2YotnFZFEjr1zCsicMWpAA");
        assert_eq!(login.patron, "00180000001");
        assert_eq!(login.token_type, Some("Bearer".to_string()));
        assert_eq!(login.expires_in, Some(3600));
    }

    #[test]
    fn test_parse_invalid_grant() {
        let result: Result<PaiaItems, PaiaFailure> =
            parse_response(401, &fixture("errors/invalid_grant.json"));

        assert_eq!(
            result,
            Err(PaiaFailure::InvalidGrant(
                "The access token was missing, invalid or expired".to_string()
            ))
        );
    }

    #[test]
    fn test_parse_access_denied() {
        let result: Result<PaiaLogin, PaiaFailure> =
            parse_response(403, &fixture("errors/access_denied.json"));

        assert_eq!(
            result,
            Err(PaiaFailure::AccessDenied("invalid patron or password".to_string()))
        );
        assert_eq!(login_error(result.unwrap_err()), PaperError::IncorrectCredentials);
    }

    #[test]
    fn test_parse_other_error() {
        let result: Result<PaiaFees, PaiaFailure> =
            parse_response(403, &fixture("errors/insufficient_scope.json"));

        assert_eq!(
            result,
            Err(PaiaFailure::Other(PaperError::ErrorWithMessage(
                "Insufficient scope".to_string()
            )))
        );
    }

    #[test]
    fn test_parse_error_in_successful_response() {
        let result: Result<PaiaItems, PaiaFailure> =
            parse_response(200, &fixture("errors/invalid_grant.json"));

        assert!(matches!(result, Err(PaiaFailure::InvalidGrant(_))));
    }

    #[test]
    fn test_parse_http_error_without_json() {
        let result: Result<PaiaItems, PaiaFailure> = parse_response(502, "Bad Gateway");

        assert_eq!(
            result,
            Err(PaiaFailure::Other(PaperError::ErrorWithMessage(
                "PAIA request failed with HTTP status 502".to_string()
            )))
        );
    }

    #[test]
    fn test_parse_malformed_json() {
        let result: Result<PaiaItems, PaiaFailure> = parse_response(200, "{\"doc\": 1}");

        assert!(matches!(
            result,
            Err(PaiaFailure::Other(PaperError::ParserError(_)))
        ));
    }

    #[test]
    fn test_error_to_paper_error() {
        assert_eq!(
            PaperError::from(PaiaFailure::InvalidGrant("expired".to_string())),
            PaperError::ErrorWithMessage("expired".to_string())
        );
        assert_eq!(
            PaperError::from(PaiaFailure::Other(PaperError::GeneralError)),
            PaperError::GeneralError
        );
    }

    #[test]
    fn test_core_url() {
        let client = PaiaClient::new("https://paia.gbv.de/DE-1/".to_string()).unwrap();

        assert_eq!(
            client.core_url("00180000001", None).unwrap().as_str(),
            "https://paia.gbv.de/DE-1/core/00180000001"
        );
        assert_eq!(
            client.core_url("00180000001", Some("items")).unwrap().as_str(),
            "https://paia.gbv.de/DE-1/core/00180000001/items"
        );
        assert_eq!(
            client.core_url("a b/c", Some("fees")).unwrap().as_str(),
            "https://paia.gbv.de/DE-1/core/a%20b%2Fc/fees"
        );
    }

    #[test]
    fn test_credentials_must_not_be_empty() {
        let mut configuration = configuration("https://paia.gbv.de/DE-1");
        assert!(credentials(&configuration).is_ok());

        configuration.password = Some("".to_string());
        assert_eq!(credentials(&configuration), Err(PaperError::CredentialsBadInput));

        configuration.password = None;
        assert_eq!(credentials(&configuration), Err(PaperError::CredentialsBadInput));
    }

    #[test]
    fn test_credentials_without_account_id_format_keep_the_username() {
        let configuration = configuration("https://paia.gbv.de/DE-18");

        assert_eq!(
            credentials(&configuration),
            Ok(("00180000001".to_string(), "secret".to_string()))
        );
    }

    #[test]
    fn test_credentials_format_the_username() {
        let configuration = berlin_configuration("https://paia.gbv.de/DE-1", " 8125017 ");

        assert_eq!(
            credentials(&configuration),
            Ok(("008125017010".to_string(), "secret".to_string()))
        );
    }

    #[test]
    fn test_credentials_with_a_blank_formatted_username_are_bad_input() {
        let configuration = berlin_configuration("https://paia.gbv.de/DE-1", "   ");

        assert_eq!(credentials(&configuration), Err(PaperError::CredentialsBadInput));
    }

    #[tokio::test]
    async fn test_sign_in_with_the_formatted_username() {
        let (base_url, server) = serve(vec![(200, fixture("login/login.json"))]).await;

        PaiaSession::sign_in(&berlin_configuration(&base_url, "8125017"))
            .await
            .unwrap();
        let requests = server.await.unwrap();

        assert!(requests[0].contains("username=008125017010"));
    }

    #[tokio::test]
    async fn test_sign_in_and_get_items() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (200, fixture("items/items.json")),
        ])
        .await;

        let mut session = PaiaSession::sign_in(&configuration(&base_url)).await.unwrap();
        let items = session.items().await.unwrap();
        let requests = server.await.unwrap();

        assert_eq!(items.doc.len(), 2);
        assert_eq!(session.patron, "00180000001");

        assert!(requests[0].starts_with("POST /auth/login HTTP/1.1"));
        assert!(requests[0].contains("grant_type=password"));
        assert!(requests[0].contains("username=00180000001"));
        assert!(requests[0].contains("password=secret"));
        assert!(requests[0].contains("scope=read_patron+read_items+write_items+read_fees"));

        assert!(requests[1].starts_with("GET /core/00180000001/items HTTP/1.1"));
        assert!(requests[1]
            .to_lowercase()
            .contains("authorization: bearer 2yotnfzfejr1zcsicmwpaa"));
    }

    #[tokio::test]
    async fn test_wrong_credentials() {
        let (base_url, server) = serve(vec![(403, fixture("errors/access_denied.json"))]).await;

        let result = PaiaSession::sign_in(&configuration(&base_url)).await;
        server.await.unwrap();

        assert!(matches!(result, Err(PaperError::IncorrectCredentials)));
    }

    #[tokio::test]
    async fn test_invalid_grant_signs_in_again_once() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (401, fixture("errors/invalid_grant.json")),
            (200, fixture("login/login.json")),
            (200, fixture("fees/fees.json")),
        ])
        .await;

        let mut session = PaiaSession::sign_in(&configuration(&base_url)).await.unwrap();
        let fees = session.fees().await.unwrap();
        let requests = server.await.unwrap();

        assert_eq!(fees.fee.len(), 1);
        assert_eq!(requests.len(), 4);
        assert!(requests[2].starts_with("POST /auth/login"));
        assert!(requests[3].starts_with("GET /core/00180000001/fees"));
    }

    #[tokio::test]
    async fn test_invalid_grant_after_signing_in_again_fails() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (401, fixture("errors/invalid_grant.json")),
            (200, fixture("login/login.json")),
            (401, fixture("errors/invalid_grant.json")),
        ])
        .await;

        let mut session = PaiaSession::sign_in(&configuration(&base_url)).await.unwrap();
        let result = session.patron().await;
        let requests = server.await.unwrap();

        assert_eq!(requests.len(), 4);
        assert_eq!(
            result,
            Err(PaperError::ErrorWithMessage(
                "The access token was missing, invalid or expired".to_string()
            ))
        );
    }

    #[tokio::test]
    async fn test_renew_posts_the_item_uri() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (200, fixture("renew/renewed.json")),
        ])
        .await;

        let mut session = PaiaSession::sign_in(&configuration(&base_url)).await.unwrap();
        let items = session
            .renew("http://uri.gbv.de/document/opac-de-18:bar:900000001")
            .await
            .unwrap();
        let requests = server.await.unwrap();

        assert_eq!(items.doc[0].renewals, Some(1));
        assert!(requests[1].starts_with("POST /core/00180000001/renew HTTP/1.1"));
        assert!(requests[1]
            .to_lowercase()
            .contains("content-type: application/json"));
        assert!(requests[1].ends_with(
            r#"{"doc":[{"item":"http://uri.gbv.de/document/opac-de-18:bar:900000001"}]}"#
        ));
    }
}
