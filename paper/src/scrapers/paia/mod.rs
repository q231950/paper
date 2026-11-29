//! PAIA, the patron API of GBV libraries (https://gbv.github.io/paia/paia.html)
//!
//! Signs in with username and password, loads patron, loans and fees and renews loans.

mod client;
mod dto;
mod mapper;
#[cfg(test)]
mod test_server;

use crate::{
    configuration::Configuration,
    error::PaperError,
    model::{Account, Loan},
};

use self::client::PaiaSession;

/// Signs in. Wrong credentials are `PaperError::IncorrectCredentials`.
pub(crate) async fn verify_credentials(configuration: &Configuration) -> Result<(), PaperError> {
    PaiaSession::sign_in(configuration).await.map(|_| ())
}

/// Signs in and loads patron, loans and fees.
/// Fees are optional: if they can't be loaded the account has no balance.
pub(crate) async fn fetch_account(configuration: &Configuration) -> Result<Account, PaperError> {
    let mut session = PaiaSession::sign_in(configuration).await?;
    let patron = session.patron().await?;
    let items = session.items().await?;
    let fees = match session.fees().await {
        Ok(fees) => Some(fees),
        Err(error) => {
            println!("Failed to load PAIA fees: {:?}", error);
            None
        }
    };

    Ok(mapper::account_from(
        &session.patron,
        &patron,
        &items,
        fees.as_ref(),
    ))
}

/// Signs in and renews the item with the given URI (the loan's renewal token).
pub(crate) async fn renew(configuration: &Configuration, item_uri: &str) -> Result<Loan, PaperError> {
    let mut session = PaiaSession::sign_in(configuration).await?;
    let items = session.renew(item_uri).await?;
    mapper::renewed_loan_from(&items)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::model::API;
    use crate::scrapers::paia::test_server::serve;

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

    #[tokio::test]
    async fn test_fetch_account() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (200, fixture("patron/patron.json")),
            (200, fixture("items/items.json")),
            (200, fixture("fees/fees.json")),
        ])
        .await;

        let account = fetch_account(&configuration(&base_url)).await.unwrap();
        server.await.unwrap();

        assert_eq!(account.account_id, "00180000001");
        assert_eq!(account.name, "Jane Doe");
        assert_eq!(account.loans.loans.len(), 2);
        assert_eq!(account.balance.unwrap().total, "1.00 EUR");
    }

    #[tokio::test]
    async fn test_fetch_account_without_fees() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (200, fixture("patron/patron.json")),
            (200, fixture("items/items.json")),
            (403, fixture("errors/insufficient_scope.json")),
        ])
        .await;

        let account = fetch_account(&configuration(&base_url)).await.unwrap();
        server.await.unwrap();

        assert_eq!(account.loans.loans.len(), 2);
        assert!(account.balance.is_none());
    }

    #[tokio::test]
    async fn test_fetch_account_with_wrong_credentials() {
        let (base_url, server) = serve(vec![(403, fixture("errors/access_denied.json"))]).await;

        let result = fetch_account(&configuration(&base_url)).await;
        server.await.unwrap();

        assert!(matches!(result, Err(PaperError::IncorrectCredentials)));
    }

    #[tokio::test]
    async fn test_verify_credentials() {
        let (base_url, server) = serve(vec![(200, fixture("login/login.json"))]).await;

        let result = verify_credentials(&configuration(&base_url)).await;
        server.await.unwrap();

        assert_eq!(result, Ok(()));
    }

    #[tokio::test]
    async fn test_renew() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (200, fixture("renew/renewed.json")),
        ])
        .await;

        let loan = renew(
            &configuration(&base_url),
            "http://uri.gbv.de/document/opac-de-18:bar:900000001",
        )
        .await
        .unwrap();
        server.await.unwrap();

        assert_eq!(loan.date_due, "01.02.2027");
        assert_eq!(loan.renewals_count, 1);
    }

    #[tokio::test]
    async fn test_refused_renewal() {
        let (base_url, server) = serve(vec![
            (200, fixture("login/login.json")),
            (200, fixture("renew/refused.json")),
        ])
        .await;

        let result = renew(
            &configuration(&base_url),
            "http://uri.gbv.de/document/opac-de-18:bar:900000001",
        )
        .await;
        server.await.unwrap();

        assert_eq!(
            result,
            Err(PaperError::ErrorWithMessage(
                "Verlängerung nicht möglich".to_string()
            ))
        );
    }
}
