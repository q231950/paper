/// How a library's PAIA interface expects the account ID (the username at sign in), if it differs
/// from the number the patron knows from their library card
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum AccountIdFormat {
    /// The Staatsbibliothek zu Berlin expects the number of the library card, which is also used
    /// to sign in to its OPAC, extended to 12 digits: `010` is appended and the result is
    /// left-padded with zeros, e.g. `8125017` becomes `008125017010`.
    ///
    /// > Explizit erwartet die Schnittstelle eine erweiterte Benutzernummer mit insgesamt 12
    /// > Ziffern. Dafür muss die auf dem Bibliotheksausweis (und zum Login im OPAC) verwendete
    /// > Nummer am Ende „010“ angehängt werden und dann ist bei Bedarf noch am Anfang mit
    /// > führenden 0en aufzufüllen, so dass die 12 Ziffern erreicht werden.
    StaatsbibliothekBerlin,
}

impl AccountIdFormat {
    /// The account ID as the library's PAIA interface expects it. Formatting is idempotent.
    pub fn format(&self, account_id: &str) -> String {
        match self {
            AccountIdFormat::StaatsbibliothekBerlin => staatsbibliothek_berlin(account_id),
        }
    }
}

/// The suffix the Staatsbibliothek zu Berlin appends to the number of the library card
const BERLIN_SUFFIX: &str = "010";
/// The length of the extended account ID of the Staatsbibliothek zu Berlin
const BERLIN_LENGTH: usize = 12;

/// Extends the number of a library card of the Staatsbibliothek zu Berlin to 12 digits.
///
/// - Surrounding whitespace is trimmed.
/// - 12 digits are already extended and stay as they are.
/// - Up to 9 digits are the number of the card: `010` is appended and the result padded to 12
///   digits. Leading zeros the patron typed are kept, so `008125017` also becomes `008125017010`.
/// - 10 or 11 digits ending in `010` are extended but not padded, e.g. `8125017010`, and are
///   padded. A card number can't have 10 or more digits, as it wouldn't fit into 12 with `010`.
/// - Anything else, e.g. letters, other characters or more than 12 digits, is not a number this
///   format knows and is passed on trimmed but otherwise unchanged, so that PAIA can refuse it
///   as wrong credentials rather than the app guessing.
fn staatsbibliothek_berlin(account_id: &str) -> String {
    let account_id = account_id.trim();
    let is_number = !account_id.is_empty() && account_id.bytes().all(|byte| byte.is_ascii_digit());
    let card_number_length = BERLIN_LENGTH - BERLIN_SUFFIX.len();

    if !is_number {
        return account_id.to_string();
    }

    let extended = if account_id.len() <= card_number_length {
        format!("{}{}", account_id, BERLIN_SUFFIX)
    } else if account_id.len() < BERLIN_LENGTH && account_id.ends_with(BERLIN_SUFFIX) {
        account_id.to_string()
    } else {
        // already extended (12 digits) or not a number this format knows
        return account_id.to_string();
    };

    format!("{:0>width$}", extended, width = BERLIN_LENGTH)
}

#[cfg(test)]
mod tests {
    use super::AccountIdFormat;

    fn berlin(account_id: &str) -> String {
        AccountIdFormat::StaatsbibliothekBerlin.format(account_id)
    }

    #[test]
    fn berlin_extends_the_card_number_to_12_digits() {
        assert_eq!(berlin("8125017"), "008125017010");
    }

    #[test]
    fn berlin_extends_card_numbers_of_any_length_up_to_9_digits() {
        assert_eq!(berlin("1"), "000000001010");
        assert_eq!(berlin("123456789"), "123456789010");
    }

    #[test]
    fn berlin_keeps_leading_zeros_of_the_card_number() {
        assert_eq!(berlin("008125017"), "008125017010");
    }

    #[test]
    fn berlin_keeps_an_extended_account_id() {
        assert_eq!(berlin("008125017010"), "008125017010");
    }

    #[test]
    fn berlin_appends_010_to_a_card_number_ending_in_010() {
        assert_eq!(berlin("1234010"), "001234010010");
    }

    #[test]
    fn berlin_pads_an_extended_but_unpadded_account_id() {
        assert_eq!(berlin("8125017010"), "008125017010");
        assert_eq!(berlin("08125017010"), "008125017010");
    }

    #[test]
    fn berlin_trims_whitespace() {
        assert_eq!(berlin("  8125017\n"), "008125017010");
        assert_eq!(berlin(" 008125017010 "), "008125017010");
    }

    #[test]
    fn berlin_is_idempotent() {
        for account_id in ["8125017", "1", "1234010", "8125017010", "008125017010"] {
            let formatted = berlin(account_id);

            assert_eq!(berlin(&formatted), formatted, "{account_id}");
        }
    }

    #[test]
    fn berlin_passes_on_what_is_not_a_card_number() {
        assert_eq!(berlin(""), "");
        assert_eq!(berlin("   "), "");
        assert_eq!(berlin("A8125017"), "A8125017");
        assert_eq!(berlin("8125 017"), "8125 017");
        assert_eq!(berlin("1234567890"), "1234567890");
        assert_eq!(berlin("1234567890123"), "1234567890123");
    }
}
