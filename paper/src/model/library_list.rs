use super::{AccountIdFormat, Library, API};

#[derive(Debug, uniffi::Object)]
pub struct LibraryList {
    pub libraries: Vec<Library>,
}

#[uniffi::export]
impl LibraryList {
    #[uniffi::constructor]
    pub fn new() -> LibraryList {
        LibraryList {
            libraries: vec![
                Library {
                    identifier: "BERLIN".to_string(),
                    name: "Berlin".to_string(),
                    subtitle: "Staatsbibliothek Preußischer Kulturbesitz".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-1), which expects the
                    // number of the library card extended to 12 digits
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-1".to_string(),
                        account_id_format: Some(AccountIdFormat::StaatsbibliothekBerlin),
                    },
                    // the K10plus SRU interface serves the catalog of the Staatsbibliothek, its
                    // StabiKat (https://stabikat.de) puts its VuFind behind a human verification
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-1".to_string(),
                        record_page_url: Some("https://stabikat.de/Record/{ppn}".to_string()),
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "MAGDEBURG".to_string(),
                    name: "Magdeburg".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-Ma9)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-Ma9".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-ma9".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "LUENEBURG".to_string(),
                    name: "Lüneburg".to_string(),
                    subtitle: "Leuphana Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-Luen4)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-Luen4".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-luen4".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "BRAUNSCHWEIG".to_string(),
                    name: "Braunschweig".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-84)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-84".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-84".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "WOLFENBUETTEL".to_string(),
                    name: "Herzog August Bibliothek Wolfenbüttel".to_string(),
                    subtitle: "Forschungs- und Studienstätte für europäische Kulturgeschichte"
                        .to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-23)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-23".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-23".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "SHLB".to_string(),
                    name: "Kiel".to_string(),
                    subtitle: "Schleswig-Holsteinische Landesbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-68)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-68".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-68".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "MUTHESIUS".to_string(),
                    name: "Kiel".to_string(),
                    subtitle: "Muthesius Kunsthochschule".to_string(),
                    api: API::Opc4v2_13Vzg6 {
                        base_url: "https://katalog.ub.uni-kiel.de".to_string(),
                        catalog_url: "https://katalog.ub.uni-kiel.de/DB=6".to_string(),
                        user_query_key: "1000".to_string(),
                    },
                    search_api: None,
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "KIEL".to_string(),
                    name: "Kiel".to_string(),
                    subtitle: "Christian-Albrechts-Universität zu Kiel".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-8)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-8".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-8".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "ILFH".to_string(),
                    name: "Schmalkalden".to_string(),
                    subtitle: "Cellarius-Hochschulbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-Shm2)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-Shm2".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-shm2".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "ILMENAU".to_string(),
                    name: "Ilmenau".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-Ilm1)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-Ilm1".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-ilm1".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HKSF".to_string(),
                    name: "Hannover".to_string(),
                    subtitle: "Kurt-Schwitters-Forum".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-960-3)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-960-3".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-960-3".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HILDESHEIM".to_string(),
                    name: "Hildesheim".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-Hil2)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-Hil2".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-hil2".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HFHH".to_string(),
                    name: "Hannover".to_string(),
                    subtitle: "Bibliothek der Hochschule Hannover".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-960)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-960".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-960".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "LUH".to_string(),
                    name: "Hannover".to_string(),
                    subtitle: "Leibniz Universität Hannover".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-89)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-89".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-89".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HELMUTSCHMIDT".to_string(),
                    name: "Helmut-Schmidt-Universität".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-705)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-705".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-705".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HARBURG".to_string(),
                    name: "Hamburg-Harburg".to_string(),
                    subtitle: "Universitätsbibliothek der TUHH".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-830)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-830".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-830".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HAFENCITYUNI".to_string(),
                    name: "Hamburg".to_string(),
                    subtitle: "HafenCity Universität".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-1373)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-1373".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-1373".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HANNOVER".to_string(),
                    name: "Hannover".to_string(),
                    subtitle: "Technische Informationsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-89)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-89".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-89".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HAMBURG".to_string(),
                    name: "Hamburg".to_string(),
                    subtitle: "Staats und Universitätsbibliothek Hamburg".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-18)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-18".to_string(),
                        account_id_format: None,
                    },
                    // PAIA has no catalog search, the library keeps searching its LBS OPAC
                    search_api: Some(API::Opc4v2_13Vzg6 {
                        base_url: "https://kataloge.hh.gbv.de".to_string(),
                        catalog_url: "https://kataloge.hh.gbv.de/DB=1".to_string(),
                        user_query_key: "1000".to_string(),
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HAMBURGPUBLIC".to_string(),
                    name: "Hamburg".to_string(),
                    subtitle: "Stiftung Hamburger Öffentliche Bücherhallen".to_string(),
                    api: API::HamburgPublic,
                    search_api: None,
                    enabled_for_search: false,
                    enabled_for_login: false,
                },
                Library {
                    identifier: "ROSTOCK".to_string(),
                    name: "Rostock".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-28)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-28".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-28".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "GREIFSWALD".to_string(),
                    name: "Greifswald".to_string(),
                    subtitle: "Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-9)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-9".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-9".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "GOETTINGEN".to_string(),
                    name: "Göttingen".to_string(),
                    subtitle: "Staats und Universitätsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-7)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-7".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-7".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "WISMAR".to_string(),
                    name: "Wismar".to_string(),
                    subtitle: "Hochschulbibliothek".to_string(),
                    api: API::Opc4v2_13Vzg6 {
                        base_url: "https://lbswis.gbv.de".to_string(),
                        catalog_url: "https://lbswis.gbv.de/DB=1".to_string(),
                        user_query_key: "1000".to_string(),
                    },
                    search_api: None,
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "ERFURT".to_string(),
                    name: "Erfurt/Gotha".to_string(),
                    subtitle: "Universitäts- und Forschungsbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-547)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-547".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-547".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "HAW".to_string(),
                    name: "Hamburg".to_string(),
                    subtitle: "Hochschule für Angewandte Wissenschaften".to_string(),
                    api: API::Opc4v2_13Vzg6 {
                        base_url: "https://kataloge.hh.gbv.de".to_string(),
                        catalog_url: "https://kataloge.hh.gbv.de/DB=2".to_string(),
                        user_query_key: "1000".to_string(),
                    },
                    search_api: None,
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "ANHALT".to_string(),
                    name: "Anhalt".to_string(),
                    subtitle: "Hochschule Anhalt".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-Kt1)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-Kt1".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-kt1".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
                Library {
                    identifier: "COMMERZ_HH".to_string(),
                    name: "Hamburg".to_string(),
                    subtitle: "Commerzbibliothek".to_string(),
                    // signs in to PAIA, the patron API of the GBV (ISIL DE-205)
                    api: API::Paia {
                        base_url: "https://paia.gbv.de/DE-205".to_string(),
                        account_id_format: None,
                    },
                    // searches the K10plus SRU interface, which serves the catalog of this library
                    search_api: Some(API::K10plusSru {
                        database: "opac-de-205".to_string(),
                        record_page_url: None,
                    }),
                    enabled_for_search: true,
                    enabled_for_login: true,
                },
            ],
        }
    }

    pub fn library_for_identifier(&self, identifier: &str) -> Option<Library> {
        self.libraries
            .iter()
            .find(|library| library.identifier == identifier)
            .cloned()
    }

    pub fn libraries(&self) -> Vec<Library> {
        self.libraries.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::LibraryList;
    use crate::model::{AccountIdFormat, API};

    #[test]
    fn berlin_searches_k10plus_and_signs_in_to_paia() {
        let berlin = LibraryList::new().library_for_identifier("BERLIN").unwrap();

        assert_eq!(
            berlin.api,
            API::Paia {
                base_url: "https://paia.gbv.de/DE-1".to_string(),
                account_id_format: Some(AccountIdFormat::StaatsbibliothekBerlin),
            }
        );
        assert_eq!(
            berlin.search_api(),
            API::K10plusSru {
                database: "opac-de-1".to_string(),
                record_page_url: Some("https://stabikat.de/Record/{ppn}".to_string()),
            }
        );
        assert!(berlin.enabled_for_search);
        assert!(berlin.enabled_for_login);
    }

    #[test]
    fn hamburg_searches_its_opac_and_signs_in_to_paia() {
        let hamburg = LibraryList::new()
            .library_for_identifier("HAMBURG")
            .unwrap();

        assert_eq!(
            hamburg.api,
            API::Paia {
                base_url: "https://paia.gbv.de/DE-18".to_string(),
                account_id_format: None,
            }
        );
        assert_eq!(
            hamburg.search_api(),
            API::Opc4v2_13Vzg6 {
                base_url: "https://kataloge.hh.gbv.de".to_string(),
                catalog_url: "https://kataloge.hh.gbv.de/DB=1".to_string(),
                user_query_key: "1000".to_string(),
            }
        );
        assert!(hamburg.enabled_for_search);
        assert!(hamburg.enabled_for_login);
    }

    #[test]
    fn gbv_libraries_search_k10plus_and_sign_in_to_paia() {
        let expected = [
            ("MAGDEBURG", "DE-Ma9", "opac-de-ma9"),
            ("LUENEBURG", "DE-Luen4", "opac-de-luen4"),
            ("BRAUNSCHWEIG", "DE-84", "opac-de-84"),
            ("WOLFENBUETTEL", "DE-23", "opac-de-23"),
            ("SHLB", "DE-68", "opac-de-68"),
            ("KIEL", "DE-8", "opac-de-8"),
            ("ILFH", "DE-Shm2", "opac-de-shm2"),
            ("ILMENAU", "DE-Ilm1", "opac-de-ilm1"),
            ("HKSF", "DE-960-3", "opac-de-960-3"),
            ("HILDESHEIM", "DE-Hil2", "opac-de-hil2"),
            ("HFHH", "DE-960", "opac-de-960"),
            ("HANNOVER", "DE-89", "opac-de-89"),
            ("LUH", "DE-89", "opac-de-89"),
            ("HELMUTSCHMIDT", "DE-705", "opac-de-705"),
            ("HARBURG", "DE-830", "opac-de-830"),
            ("HAFENCITYUNI", "DE-1373", "opac-de-1373"),
            ("ROSTOCK", "DE-28", "opac-de-28"),
            ("GREIFSWALD", "DE-9", "opac-de-9"),
            ("GOETTINGEN", "DE-7", "opac-de-7"),
            ("ERFURT", "DE-547", "opac-de-547"),
            ("ANHALT", "DE-Kt1", "opac-de-kt1"),
            ("COMMERZ_HH", "DE-205", "opac-de-205"),
        ];
        let list = LibraryList::new();

        for (identifier, isil, database) in expected {
            let library = list.library_for_identifier(identifier).unwrap();

            assert_eq!(
                library.api,
                API::Paia {
                    base_url: format!("https://paia.gbv.de/{isil}"),
                    account_id_format: None,
                },
                "{identifier}"
            );
            assert_eq!(
                library.search_api(),
                API::K10plusSru {
                    database: database.to_string(),
                    record_page_url: None,
                },
                "{identifier}"
            );
            assert!(library.enabled_for_search, "{identifier}");
            assert!(library.enabled_for_login, "{identifier}");
        }
    }

    #[test]
    fn only_berlin_formats_the_account_id() {
        for library in LibraryList::new().libraries() {
            let format = match library.api {
                API::Paia {
                    account_id_format, ..
                } => account_id_format,
                _ => None,
            };

            if library.identifier == "BERLIN" {
                assert_eq!(format, Some(AccountIdFormat::StaatsbibliothekBerlin));
            } else {
                assert_eq!(format, None, "{}", library.identifier);
            }
        }
    }

    #[test]
    fn libraries_without_paia_keep_their_opac() {
        let list = LibraryList::new();

        for identifier in ["MUTHESIUS", "WISMAR", "HAW"] {
            let library = list.library_for_identifier(identifier).unwrap();

            assert!(matches!(library.api, API::Opc4v2_13Vzg6 { .. }), "{identifier}");
            assert_eq!(library.search_api, None, "{identifier}");
        }
    }

    #[test]
    fn stabikat_is_not_a_separate_library() {
        assert_eq!(LibraryList::new().library_for_identifier("STABIKAT"), None);
    }

    #[test]
    fn libraries_without_search_api_search_with_their_api() {
        let haw = LibraryList::new().library_for_identifier("HAW").unwrap();

        assert_eq!(haw.search_api, None);
        assert_eq!(haw.search_api(), haw.api);
    }

    #[test]
    fn library_identifiers_are_unique() {
        let libraries = LibraryList::new().libraries();
        let mut identifiers: Vec<_> = libraries.iter().map(|l| l.identifier.clone()).collect();
        identifiers.sort();
        identifiers.dedup();

        assert_eq!(identifiers.len(), libraries.len());
    }
}
