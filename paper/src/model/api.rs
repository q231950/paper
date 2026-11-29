use super::AccountIdFormat;

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum API {
    HamburgPublic,
    Opc4v2_13Vzg6 {
        base_url: String,
        catalog_url: String,
        user_query_key: String,
    },
    /// A VuFind discovery system, e.g. https://stabikat.de
    VuFind {
        base_url: String,
    },
    /// A database of the K10plus SRU interface, e.g. `opac-de-1` of the Staatsbibliothek zu Berlin
    /// https://wiki.k10plus.de/display/K10PLUS/SRU
    ///
    /// `record_page_url` is the URL of a record's page in the library's catalog, `{ppn}` stands
    /// for its PPN, e.g. `https://stabikat.de/Record/{ppn}`
    K10plusSru {
        database: String,
        record_page_url: Option<String>,
    },
    /// The PAIA patron API of a GBV library, e.g. `https://paia.gbv.de/DE-1` for the
    /// Staatsbibliothek zu Berlin or `https://paia.gbv.de/DE-18` for the Staats- und
    /// Universitätsbibliothek Hamburg. It is used to sign in and to load and renew loans and fees.
    /// https://gbv.github.io/paia/paia.html
    ///
    /// `account_id_format` turns the account ID the patron entered into the one the library's
    /// PAIA interface expects, e.g. for the Staatsbibliothek zu Berlin. Without it the account ID
    /// is used as entered.
    Paia {
        base_url: String,
        account_id_format: Option<AccountIdFormat>,
    },
}

impl API {
    pub fn base_url(&self) -> String {
        match self {
            API::HamburgPublic => "https://www.buecherhallen.de".to_string(),
            API::Opc4v2_13Vzg6 { base_url, .. } => base_url.clone(),
            API::VuFind { base_url } => base_url.trim_end_matches('/').to_string(),
            API::K10plusSru { .. } => "https://sru.k10plus.de".to_string(),
            API::Paia { base_url, .. } => base_url.trim_end_matches('/').to_string(),
        }
    }

    /// The account ID as the library system expects it to sign in, formatted with the
    /// `account_id_format` of a PAIA library that has one, otherwise as entered
    pub fn account_id(&self, account_id: &str) -> String {
        match self {
            API::Paia {
                account_id_format: Some(format),
                ..
            } => format.format(account_id),
            _ => account_id.to_string(),
        }
    }

    pub fn catalog_url(&self) -> String {
        match self {
            API::HamburgPublic => "https://buecherhallen.de".to_string(),
            API::Opc4v2_13Vzg6 { catalog_url, .. } => catalog_url.clone(),
            API::VuFind { .. } | API::K10plusSru { .. } | API::Paia { .. } => self.base_url(),
        }
    }

    pub fn login_url(&self) -> Option<String> {
        match self {
            API::HamburgPublic => None,
            API::Opc4v2_13Vzg6 { .. } => Some(format!("{}/LBS_WEB/login", self.base_url().clone())),
            API::Paia { .. } => Some(format!("{}/auth/login", self.base_url())),
            API::VuFind { .. } | API::K10plusSru { .. } => None,
        }
    }

    pub fn session_url(&self) -> Option<String> {
        //https://kataloge.hh.gbv.de/LBS_WEB/borrower/loans.htm
        match self {
            API::HamburgPublic => None,
            API::Opc4v2_13Vzg6 { .. } => Some(format!(
                "{}/LBS_WEB/borrower/loans.htm",
                self.base_url().clone()
            )),
            API::VuFind { .. } | API::K10plusSru { .. } | API::Paia { .. } => None,
        }
    }

    pub fn user_query_key(&self) -> Option<String> {
        match self {
            API::HamburgPublic => None,
            API::Opc4v2_13Vzg6 { user_query_key, .. } => Some(user_query_key.clone()),
            API::VuFind { .. } | API::K10plusSru { .. } | API::Paia { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{AccountIdFormat, API};

    #[test]
    fn test_login_url() {
        let api_config = API::Opc4v2_13Vzg6 {
            base_url: String::from("https://example.com"),
            catalog_url: String::from("https://example.com"),
            user_query_key: String::from("1000"),
        };

        let expected_url = "https://example.com/LBS_WEB/login";
        assert_eq!(api_config.login_url(), Some(expected_url.to_string()));
    }

    #[test]
    fn test_user_query_key() {
        let api_config = API::Opc4v2_13Vzg6 {
            base_url: String::from("https://example.com"),
            catalog_url: String::from("https://example.com"),
            user_query_key: String::from("1000"),
        };

        let expected_key = "1000";
        assert_eq!(api_config.user_query_key(), Some(expected_key.to_string()));
    }

    #[test]
    fn test_user_query_key_none() {
        let api_config = API::HamburgPublic;

        assert_eq!(api_config.user_query_key(), None);
    }

    #[test]
    fn test_vufind_urls() {
        let api_config = API::VuFind {
            base_url: String::from("https://stabikat.de/"),
        };

        assert_eq!(api_config.base_url(), "https://stabikat.de");
        assert_eq!(api_config.catalog_url(), "https://stabikat.de");
        assert_eq!(api_config.login_url(), None);
        assert_eq!(api_config.session_url(), None);
        assert_eq!(api_config.user_query_key(), None);
    }

    #[test]
    fn test_k10plus_sru_urls() {
        let api_config = API::K10plusSru {
            database: String::from("opac-de-1"),
            record_page_url: None,
        };

        assert_eq!(api_config.base_url(), "https://sru.k10plus.de");
        assert_eq!(api_config.catalog_url(), "https://sru.k10plus.de");
        assert_eq!(api_config.login_url(), None);
        assert_eq!(api_config.session_url(), None);
        assert_eq!(api_config.user_query_key(), None);
    }

    #[test]
    fn test_paia_urls() {
        let api_config = API::Paia {
            base_url: String::from("https://paia.gbv.de/DE-1/"),
            account_id_format: None,
        };

        assert_eq!(api_config.base_url(), "https://paia.gbv.de/DE-1");
        assert_eq!(api_config.catalog_url(), "https://paia.gbv.de/DE-1");
        assert_eq!(
            api_config.login_url(),
            Some("https://paia.gbv.de/DE-1/auth/login".to_string())
        );
        assert_eq!(api_config.session_url(), None);
        assert_eq!(api_config.user_query_key(), None);
    }

    #[test]
    fn test_paia_account_id_without_format_is_used_as_entered() {
        let api_config = API::Paia {
            base_url: String::from("https://paia.gbv.de/DE-18"),
            account_id_format: None,
        };

        assert_eq!(api_config.account_id(" 8125017 "), " 8125017 ");
    }

    #[test]
    fn test_paia_account_id_with_format_is_formatted() {
        let api_config = API::Paia {
            base_url: String::from("https://paia.gbv.de/DE-1"),
            account_id_format: Some(AccountIdFormat::StaatsbibliothekBerlin),
        };

        assert_eq!(api_config.account_id("8125017"), "008125017010");
    }

    #[test]
    fn test_account_id_of_other_apis_is_used_as_entered() {
        let api_config = API::Opc4v2_13Vzg6 {
            base_url: String::from("https://example.com"),
            catalog_url: String::from("https://example.com"),
            user_query_key: String::from("1000"),
        };

        assert_eq!(api_config.account_id("8125017"), "8125017");
    }
}
