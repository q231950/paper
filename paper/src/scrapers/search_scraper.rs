use crate::api::APIClient;
use crate::error::PaperError;
use crate::model::{SearchResultList, API};
use crate::scrapers::k10plus_sru::K10plusSruSearchScraper;
use crate::scrapers::opc4v2_13vzg6::Opc4v2_13Vzg6SearchScraper;
use crate::scrapers::public_hamburg::HamburgPublicSearchScraper;
use crate::scrapers::vufind::VuFindSearchScraper;
use reqwest::Client;

#[derive(uniffi::Object)]
pub struct SearchScraper {
    configuration: API,
}

#[uniffi::export(async_runtime = "tokio")]
impl SearchScraper {
    #[uniffi::constructor]
    pub fn new(configuration: API) -> Self {
        Self {
            configuration: configuration,
        }
    }

    pub async fn search(
        &self,
        text: &str,
        next_page_url: Option<String>,
    ) -> Result<SearchResultList, PaperError> {
        match self.configuration {
            API::HamburgPublic => {
                let search_scraper = HamburgPublicSearchScraper {};
                search_scraper.search(text, next_page_url).await
            }
            API::Opc4v2_13Vzg6 { .. } => {
                let client = Client::new();
                let api_client =
                    APIClient::new_with_network_client(client, self.configuration.base_url());

                let search_scraper = Opc4v2_13Vzg6SearchScraper {};
                search_scraper
                    .search(text, next_page_url, &api_client)
                    .await
            }
            API::VuFind { .. } => {
                let search_scraper = VuFindSearchScraper {
                    base_url: self.configuration.base_url(),
                };
                search_scraper.search(text, next_page_url).await
            }
            API::K10plusSru { ref database, .. } => {
                let search_scraper = K10plusSruSearchScraper {
                    base_url: self.configuration.base_url(),
                    database: database.clone(),
                };
                search_scraper.search(text, next_page_url).await
            }
            // PAIA is a patron API without a catalog search, PAIA libraries search via `search_api`
            API::Paia { .. } => Err(PaperError::NotImplementedError),
        }
    }
}
