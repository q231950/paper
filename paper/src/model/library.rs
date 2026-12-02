use super::API;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Library {
    pub identifier: String,
    pub name: String,
    pub subtitle: String,
    /// The library system used to sign in, for the account, loans and renewals and, unless
    /// `search_api` is set, for search
    pub api: API,
    /// The library system used to search and to load search result details, if it differs
    /// from `api`, e.g. the K10plus SRU interface instead of the library's OPAC
    pub search_api: Option<API>,
    pub enabled_for_search: bool,
    pub enabled_for_login: bool,
}

impl Library {
    /// The library system used to search and to load search result details
    pub fn search_api(&self) -> API {
        self.search_api.clone().unwrap_or_else(|| self.api.clone())
    }
}

/// The library system used to search and to load search result details: `search_api` if it is
/// set, otherwise `api`. Exported, because uniffi doesn't export methods of records.
#[uniffi::export]
pub fn library_search_api(library: Library) -> API {
    library.search_api()
}

#[cfg(test)]
mod tests {
    use super::{library_search_api, Library};
    use crate::model::API;

    fn library(search_api: Option<API>) -> Library {
        Library {
            identifier: "TEST".to_string(),
            name: "Test".to_string(),
            subtitle: "Test library".to_string(),
            api: API::HamburgPublic,
            search_api,
            enabled_for_search: true,
            enabled_for_login: true,
        }
    }

    #[test]
    fn library_search_api_is_the_search_api_if_set() {
        let search_api = API::K10plusSru {
            database: "opac-de-1".to_string(),
            record_page_url: None,
        };

        assert_eq!(library_search_api(library(Some(search_api.clone()))), search_api);
    }

    #[test]
    fn library_search_api_is_the_api_without_a_search_api() {
        assert_eq!(library_search_api(library(None)), API::HamburgPublic);
    }
}
