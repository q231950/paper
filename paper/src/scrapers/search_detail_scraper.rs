use crate::api::APIClient;
use crate::error::PaperError;
use crate::model::Availability;
use crate::model::AvailabilityStatus;
use crate::model::Loan;
use crate::model::SearchResultDetail;
use crate::model::API;

use super::k10plus_sru::K10plusSruSearchDetailScraper;
use super::opc4v2_13vzg6::Opc4v2_13Vzg6SearchDetailScraper;
use super::public_hamburg::HamburgPublicSearchDetailScraper;
use super::vufind::VuFindSearchDetailScraper;

#[derive(uniffi::Object)]
pub(crate) struct SearchDetailScraper {
    configuration: API,
}

#[uniffi::export(async_runtime = "tokio")]
impl SearchDetailScraper {
    #[uniffi::constructor]
    pub fn new(configuration: API) -> Self {
        Self {
            configuration: configuration,
        }
    }

    async fn details_for_url(&self, url: String) -> Result<SearchResultDetail, PaperError> {
        let client = reqwest::ClientBuilder::new().cookie_store(true).build()?;
        self.details_for_url_on_current_runtime(&client, url).await
    }

    pub fn status(&self, availabilities: Vec<Availability>) -> AvailabilityStatus {
        if availabilities.is_empty() {
            return AvailabilityStatus::NoneAvailable {};
        }

        let available_count = availabilities
            .iter()
            .filter(|a| matches!(a, Availability::Available(_)))
            .count();

        match available_count {
            0 => AvailabilityStatus::NoneAvailable {},
            n if n == availabilities.len() => AvailabilityStatus::AllAvailable {},
            _ => AvailabilityStatus::SomeAvailable {},
        }
    }
}

impl SearchDetailScraper {
    pub(crate) async fn details(
        &self,
        for_loan: Loan,
        client: &reqwest::Client,
    ) -> Result<Loan, PaperError> {
        println!("Getting detail for {:?}", for_loan.item_number);

        let detail = self
            .details_for_url_on_current_runtime(
                client,
                for_loan
                    .search_result_detail_url
                    .clone()
                    .ok_or_else(|| PaperError::ParseErrorSearchResultDetail)?,
            )
            .await;

        return match detail {
            Ok(d) => Ok(for_loan.with_details(d)),
            Err(e) => Err(e),
        };
    }

    async fn details_for_url_on_current_runtime(
        &self,
        client: &reqwest::Client,
        url: String,
    ) -> Result<SearchResultDetail, PaperError> {
        let api_client =
            APIClient::new_with_network_client(client.to_owned(), self.configuration.catalog_url());

        match self.configuration {
            crate::model::API::HamburgPublic => {
                let document = api_client.get_html_at_path(url).await?;
                Ok(HamburgPublicSearchDetailScraper::search_result_detail_from(document).await)
            }
            crate::model::API::Opc4v2_13Vzg6 { .. } => {
                let document = api_client.get_html_at_path(url).await?;
                Opc4v2_13Vzg6SearchDetailScraper {}.search_detail_from(document)
            }
            crate::model::API::VuFind { .. } => {
                let document = api_client.get_html_at_path(url).await?;
                VuFindSearchDetailScraper {
                    base_url: self.configuration.base_url(),
                }
                .search_detail_from(document)
            }
            // the SRU interface returns MARC XML instead of HTML
            crate::model::API::K10plusSru {
                ref database,
                ref record_page_url,
            } => {
                let xml = api_client.get_xml(url).await?;
                K10plusSruSearchDetailScraper {
                    database: database.clone(),
                    record_page_url: record_page_url.clone(),
                }
                .search_detail(client, xml)
                .await
            }
            // PAIA is a patron API without a catalog, PAIA libraries search via `search_api`
            crate::model::API::Paia { .. } => Err(PaperError::NotImplementedError),
        }
    }
}
