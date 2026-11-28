//! Pure functions from PAIA responses to paper's models

use chrono::{DateTime, NaiveDate};
use once_cell::sync::Lazy;
use regex::Regex;

use crate::{
    error::PaperError,
    model::{Account, Balance, Charge, DataEntry, Loan, Loans, SearchResultDetail},
};

use super::dto::{PaiaDocument, PaiaFee, PaiaFees, PaiaItems, PaiaPatron};

/// PAIA document status of an item that is on loan ("held")
const STATUS_HELD: u8 = 3;

/// The trailing year of `about`, e.g. ` (2020)`, ` ([2020])` or ` (Oktober 2024)`
static TRAILING_YEAR: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\s*\([^()]*\d{4}[^()]*\)\s*$").expect("regex must be valid"));

/// Life dates of an author, e.g. ` *1968-*`
static LIFE_DATES: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\s*\*[^*]*\*").expect("regex must be valid"));

pub(crate) fn account_from(
    patron_id: &str,
    patron: &PaiaPatron,
    items: &PaiaItems,
    fees: Option<&PaiaFees>,
) -> Account {
    let mut account = Account::new();
    account.account_id = patron_id.to_string();
    account.name = patron.name.clone().unwrap_or_default();
    account.address = patron.address.clone().unwrap_or_default();
    account.email = patron.email.clone().unwrap_or_default();
    account.loans = loans_from(items);
    account.balance = fees.map(balance_from);
    account
}

/// Only documents on loan (status 3) become loans, reservations and orders are skipped for now.
pub(crate) fn loans_from(items: &PaiaItems) -> Loans {
    Loans {
        loans: items
            .doc
            .iter()
            .filter(|document| document.status == STATUS_HELD)
            .map(loan_from)
            .collect(),
    }
}

pub(crate) fn loan_from(document: &PaiaDocument) -> Loan {
    let (title, author) = document
        .about
        .as_deref()
        .map(title_and_author)
        .unwrap_or_default();

    let mut details = SearchResultDetail::new();
    details.medium_title = Some(title.clone()).filter(|title| !title.is_empty());
    details.medium_author = Some(author.clone()).filter(|author| !author.is_empty());
    details.full_title = document.about.clone();
    details.signature = document.label.clone();
    if let Some(storage) = document.storage.as_deref().map(strip_html) {
        if !storage.is_empty() {
            details.data_entries.push(DataEntry {
                label: "Standort".to_string(),
                value: storage,
            });
        }
    }

    let mut loan = Loan::new();
    loan.title = title;
    loan.author = author;
    loan.can_renew = document.canrenew.unwrap_or(false);
    loan.renewal_token = document.item.clone();
    loan.renewals_count = document
        .renewals
        .map(|renewals| renewals.min(u8::MAX as u32) as u8)
        .unwrap_or(0);
    loan.date_due = document.endtime.as_deref().map(date_string).unwrap_or_default();
    loan.borrowed_at = document
        .starttime
        .as_deref()
        .map(date_string)
        .unwrap_or_default();
    loan.item_number = document
        .item
        .as_deref()
        .map(|item| barcode(item).unwrap_or(item).to_string())
        .unwrap_or_default();
    loan.locked_by_preorder = document.queue.unwrap_or(0) > 0;
    loan.details = details;
    loan
}

/// The loan of a renew response. A refused renewal is reported in the document's `error`.
pub(crate) fn renewed_loan_from(items: &PaiaItems) -> Result<Loan, PaperError> {
    let document = items.doc.first().ok_or(PaperError::FailedToParseRenewedLoan)?;

    if let Some(error) = document.error.as_deref().filter(|error| !error.is_empty()) {
        return Err(PaperError::ErrorWithMessage(error.to_string()));
    }

    if document.status != STATUS_HELD {
        return Err(PaperError::FailedToRenewLoanBecauseItIsNotLoaned);
    }

    Ok(loan_from(document))
}

pub(crate) fn balance_from(fees: &PaiaFees) -> Balance {
    Balance {
        total: fees
            .amount
            .clone()
            .unwrap_or_else(|| "0.00 EUR".to_string()),
        charges: fees.fee.iter().map(charge_from).collect(),
    }
}

pub(crate) fn charge_from(fee: &PaiaFee) -> Charge {
    let mut charge = Charge::new();
    charge.timestamp = fee.date.as_deref().and_then(timestamp).unwrap_or(0);
    charge.amount_owed = fee.amount.as_deref().and_then(amount).unwrap_or(0.0);
    charge.item = fee.about.clone().unwrap_or_default();
    charge.reason = fee
        .feetype
        .clone()
        .or_else(|| fee.about.clone())
        .unwrap_or_default();
    charge
}

/// Splits `Title : subtitle / Author *1968-* (2020)` into title and author.
/// The trailing year and the author's life dates are dropped.
pub(crate) fn title_and_author(about: &str) -> (String, String) {
    let about = TRAILING_YEAR.replace(about.trim(), "");

    match about.split_once(" / ") {
        Some((title, author)) => (
            title.trim().to_string(),
            LIFE_DATES.replace_all(author, "").trim().to_string(),
        ),
        None => (about.trim().to_string(), "".to_string()),
    }
}

/// The barcode of an item URI, e.g. `http://uri.gbv.de/document/opac-de-18:bar:123456789`
pub(crate) fn barcode(item_uri: &str) -> Option<&str> {
    item_uri
        .rsplit_once(":bar:")
        .map(|(_, barcode)| barcode)
        .filter(|barcode| !barcode.is_empty())
}

/// `2027-01-04` or `2027-01-04T10:00:00+01:00` as `04.01.2027`, the format the app expects.
/// Unknown formats are passed on unchanged.
pub(crate) fn date_string(date: &str) -> String {
    let date = date.trim();
    let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .ok()
        .or_else(|| {
            DateTime::parse_from_rfc3339(date)
                .ok()
                .map(|date_time| date_time.date_naive())
        });

    match parsed {
        Some(date) => date.format("%d.%m.%Y").to_string(),
        None => date.to_string(),
    }
}

/// Seconds since the epoch of `2025-05-01T00:44:10+02:00`, or of midnight UTC of `2025-05-01`
pub(crate) fn timestamp(date: &str) -> Option<i64> {
    let date = date.trim();
    DateTime::parse_from_rfc3339(date)
        .map(|date_time| date_time.timestamp())
        .ok()
        .or_else(|| {
            NaiveDate::parse_from_str(date, "%Y-%m-%d")
                .ok()
                .and_then(|date| date.and_hms_opt(0, 0, 0))
                .map(|date_time| date_time.and_utc().timestamp())
        })
}

/// `1.00 EUR` as `1.0`
pub(crate) fn amount(amount: &str) -> Option<f64> {
    amount
        .split_whitespace()
        .next()
        .and_then(|number| number.replace(',', ".").parse::<f64>().ok())
}

/// The text of an HTML snippet, e.g. `<b>Ausleihzentrum</b> Staats- und Universitätsbibliothek`
pub(crate) fn strip_html(html: &str) -> String {
    let fragment = scraper::Html::parse_fragment(html);
    let text: String = fragment.root_element().text().collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::scrapers::paia::dto::{PaiaFees, PaiaItems, PaiaPatron};

    fn fixture(path: &str) -> String {
        fs::read_to_string(format!("src/fixtures/paia/{}", path))
            .expect("Something went wrong reading the file")
    }

    fn items(path: &str) -> PaiaItems {
        serde_json::from_str(&fixture(path)).unwrap()
    }

    fn fees(path: &str) -> PaiaFees {
        serde_json::from_str(&fixture(path)).unwrap()
    }

    #[test]
    fn test_loans_from_items() {
        let loans = loans_from(&items("items/items.json")).loans;

        assert_eq!(loans.len(), 2);
        let loan = &loans[0];
        assert_eq!(loan.title, "Beispielbuch : ein Untertitel");
        assert_eq!(loan.author, "Mustermann, Max");
        assert_eq!(loan.date_due, "04.01.2027");
        assert_eq!(loan.borrowed_at, "23.11.2026");
        assert_eq!(loan.item_number, "900000001");
        assert_eq!(
            loan.renewal_token,
            Some("http://uri.gbv.de/document/opac-de-18:bar:900000001".to_string())
        );
        assert!(loan.can_renew);
        assert_eq!(loan.renewals_count, 0);
        assert!(!loan.locked_by_preorder);
        assert_eq!(loan.details.signature, Some("SUB-SB:A 2020/0001".to_string()));
        assert_eq!(loan.details.medium_title, Some("Beispielbuch : ein Untertitel".to_string()));
        assert_eq!(loan.details.medium_author, Some("Mustermann, Max".to_string()));
        assert_eq!(
            loan.details.data_entries,
            vec![DataEntry {
                label: "Standort".to_string(),
                value: "Ausleihzentrum Staats- und Universitätsbibliothek".to_string(),
            }]
        );

        assert_eq!(loans[1].title, "Zweites Beispiel");
        assert_eq!(loans[1].author, "Musterfrau, Erika");
        assert_eq!(loans[1].item_number, "900000002");
    }

    #[test]
    fn test_only_held_documents_become_loans() {
        let loans = loans_from(&items("items/items_mixed_status.json")).loans;

        assert_eq!(loans.len(), 2);
        let loan = &loans[0];
        assert_eq!(loan.title, "Ausgeliehenes Buch");
        assert_eq!(loan.author, "Musterfrau, Erika");
        assert!(!loan.can_renew);
        assert_eq!(loan.renewals_count, 3);
        assert!(loan.locked_by_preorder);
        assert_eq!(loan.date_due, "01.12.2026");
        assert!(loan.details.data_entries.is_empty());
    }

    #[test]
    fn test_loan_without_optional_fields() {
        let loans = loans_from(&items("items/items_mixed_status.json")).loans;
        let loan = &loans[1];

        assert_eq!(loan.title, "");
        assert_eq!(loan.author, "");
        assert_eq!(loan.date_due, "");
        assert_eq!(loan.item_number, "");
        assert_eq!(loan.renewal_token, None);
        assert!(!loan.can_renew);
        assert_eq!(loan.details.signature, None);
    }

    #[test]
    fn test_no_loans() {
        assert!(loans_from(&items("items/items_empty.json")).loans.is_empty());
    }

    #[test]
    fn test_account_from_patron_items_and_fees() {
        let patron: PaiaPatron = serde_json::from_str(&fixture("patron/patron.json")).unwrap();
        let fees = fees("fees/fees.json");
        let account = account_from("00180000001", &patron, &items("items/items.json"), Some(&fees));

        assert_eq!(account.account_id, "00180000001");
        assert_eq!(account.name, "Jane Doe");
        assert_eq!(account.email, "jane.doe@example.com");
        assert_eq!(account.address, "Musterstraße 1, 20146 Hamburg");
        assert_eq!(account.loans.loans.len(), 2);
        assert_eq!(account.balance.unwrap().charges.len(), 1);
        assert_eq!(patron.expires, Some("2027-12-31".to_string()));
        assert_eq!(patron.status, Some(0));
        assert_eq!(patron.patron_type, vec!["de-18:user-type:20".to_string()]);
    }

    #[test]
    fn test_account_without_fees_has_no_balance() {
        let patron: PaiaPatron = serde_json::from_str(&fixture("patron/patron.json")).unwrap();
        let account = account_from("00180000001", &patron, &items("items/items_empty.json"), None);

        assert!(account.balance.is_none());
        assert!(account.loans.loans.is_empty());
    }

    #[test]
    fn test_balance_from_fees() {
        let balance = balance_from(&fees("fees/fees.json"));

        assert_eq!(balance.total, "1.00 EUR");
        assert_eq!(balance.charges.len(), 1);
        let charge = &balance.charges[0];
        assert_eq!(charge.amount_owed, 1.0);
        assert_eq!(charge.amount_payed, 0.0);
        // 2025-05-02T00:44:10+02:00
        assert_eq!(charge.timestamp, 1746139450);
        assert_eq!(charge.reason, "Mahngebuehr");
        assert_eq!(
            charge.item,
            "Drittes Beispiel : Aufzeichnungen / Mustermann, Max *1894-1963* (Oktober 2024)"
        );
    }

    #[test]
    fn test_balance_without_fees() {
        let balance = balance_from(&fees("fees/fees_empty.json"));

        assert_eq!(balance.total, "0.00 EUR");
        assert!(balance.charges.is_empty());
    }

    #[test]
    fn test_renewed_loan() {
        let loan = renewed_loan_from(&items("renew/renewed.json")).unwrap();

        assert_eq!(loan.date_due, "01.02.2027");
        assert_eq!(loan.renewals_count, 1);
        assert!(loan.can_renew);
        assert_eq!(loan.item_number, "900000001");
    }

    #[test]
    fn test_refused_renewal_is_an_error() {
        assert_eq!(
            renewed_loan_from(&items("renew/refused.json")),
            Err(PaperError::ErrorWithMessage(
                "Verlängerung nicht möglich".to_string()
            ))
        );
    }

    #[test]
    fn test_renewal_without_document_is_an_error() {
        assert_eq!(
            renewed_loan_from(&items("items/items_empty.json")),
            Err(PaperError::FailedToParseRenewedLoan)
        );
    }

    #[test]
    fn test_renewal_of_item_not_on_loan_is_an_error() {
        let items: PaiaItems =
            serde_json::from_str(r#"{"doc":[{"status":1,"item":"x:bar:1"}]}"#).unwrap();

        assert_eq!(
            renewed_loan_from(&items),
            Err(PaperError::FailedToRenewLoanBecauseItIsNotLoaned)
        );
    }

    #[test]
    fn test_title_and_author() {
        assert_eq!(
            title_and_author("Metaanalyse / Eisend, Martin *1968-* (2020)"),
            ("Metaanalyse".to_string(), "Eisend, Martin".to_string())
        );
        assert_eq!(
            title_and_author("Along the road : Aufzeichnungen / Huxley, Aldous *1894-1963* (Oktober 2024)"),
            ("Along the road : Aufzeichnungen".to_string(), "Huxley, Aldous".to_string())
        );
        assert_eq!(
            title_and_author("Ein Titel / Autor, A. ([2020])"),
            ("Ein Titel".to_string(), "Autor, A.".to_string())
        );
        assert_eq!(
            title_and_author("Ohne Autor (2021)"),
            ("Ohne Autor".to_string(), "".to_string())
        );
        // a trailing parenthesis without a year is part of the title
        assert_eq!(
            title_and_author("Titel (Band zwei)"),
            ("Titel (Band zwei)".to_string(), "".to_string())
        );
        assert_eq!(
            title_and_author("A / B / C (1999)"),
            ("A".to_string(), "B / C".to_string())
        );
    }

    #[test]
    fn test_barcode() {
        assert_eq!(
            barcode("http://uri.gbv.de/document/opac-de-18:bar:900000001"),
            Some("900000001")
        );
        assert_eq!(barcode("http://uri.gbv.de/document/opac-de-18:ppn:1234567890"), None);
        assert_eq!(barcode("http://uri.gbv.de/document/opac-de-18:bar:"), None);
    }

    #[test]
    fn test_item_number_falls_back_to_item_uri() {
        let items: PaiaItems =
            serde_json::from_str(r#"{"doc":[{"status":3,"item":"http://example.com/item/1"}]}"#)
                .unwrap();

        assert_eq!(loans_from(&items).loans[0].item_number, "http://example.com/item/1");
    }

    #[test]
    fn test_date_string() {
        assert_eq!(date_string("2027-01-04"), "04.01.2027");
        assert_eq!(date_string("2027-01-04T23:59:59+01:00"), "04.01.2027");
        assert_eq!(date_string("someday"), "someday");
    }

    #[test]
    fn test_timestamp() {
        assert_eq!(timestamp("2025-05-02T00:44:10+02:00"), Some(1746139450));
        assert_eq!(timestamp("1970-01-02"), Some(86400));
        assert_eq!(timestamp("yesterday"), None);
    }

    #[test]
    fn test_amount() {
        assert_eq!(amount("1.00 EUR"), Some(1.0));
        assert_eq!(amount("12.50 EUR"), Some(12.5));
        assert_eq!(amount("2,30 EUR"), Some(2.3));
        assert_eq!(amount("EUR"), None);
        assert_eq!(amount(""), None);
    }

    #[test]
    fn test_renewals_count_saturates() {
        let items: PaiaItems =
            serde_json::from_str(r#"{"doc":[{"status":3,"renewals":1000}]}"#).unwrap();

        assert_eq!(loans_from(&items).loans[0].renewals_count, u8::MAX);
    }

    #[test]
    fn test_strip_html() {
        assert_eq!(
            strip_html("<b>Ausleihzentrum</b> Staats- und Universitätsbibliothek"),
            "Ausleihzentrum Staats- und Universitätsbibliothek"
        );
        assert_eq!(strip_html("Lesesaal &amp; Freihand"), "Lesesaal & Freihand");
        assert_eq!(strip_html("  "), "");
    }
}
