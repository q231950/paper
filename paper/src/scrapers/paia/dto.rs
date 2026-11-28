//! Serde types of the PAIA responses, see https://gbv.github.io/paia/paia.html
//!
//! Optional fields are optional in the spec, so every one of them is an `Option` and lists
//! default to empty. Not every field is mapped yet, so some are never read.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// Response of `POST auth/login`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaLogin {
    pub(crate) access_token: String,
    pub(crate) token_type: Option<String>,
    pub(crate) expires_in: Option<u64>,
    pub(crate) patron: String,
    pub(crate) scope: Option<String>,
}

/// Response of `GET core/{patron}`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaPatron {
    pub(crate) name: Option<String>,
    pub(crate) email: Option<String>,
    pub(crate) address: Option<String>,
    pub(crate) expires: Option<String>,
    pub(crate) status: Option<u8>,
    #[serde(rename = "type", default)]
    pub(crate) patron_type: Vec<String>,
    pub(crate) note: Option<String>,
}

/// Response of `GET core/{patron}/items` and `POST core/{patron}/renew`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaItems {
    #[serde(default)]
    pub(crate) doc: Vec<PaiaDocument>,
}

/// A document of `PaiaItems`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaDocument {
    /// 0 none, 1 reserved, 2 ordered, 3 held (on loan), 4 provided, 5 rejected
    pub(crate) status: u8,
    pub(crate) item: Option<String>,
    pub(crate) edition: Option<String>,
    pub(crate) requested: Option<String>,
    pub(crate) about: Option<String>,
    pub(crate) label: Option<String>,
    pub(crate) comment: Option<String>,
    pub(crate) queue: Option<u32>,
    pub(crate) renewals: Option<u32>,
    pub(crate) reminder: Option<u32>,
    pub(crate) starttime: Option<String>,
    pub(crate) endtime: Option<String>,
    pub(crate) canrenew: Option<bool>,
    pub(crate) cancancel: Option<bool>,
    pub(crate) error: Option<String>,
    pub(crate) storage: Option<String>,
    pub(crate) storageid: Option<String>,
}

/// Response of `GET core/{patron}/fees`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaFees {
    pub(crate) amount: Option<String>,
    #[serde(default)]
    pub(crate) fee: Vec<PaiaFee>,
}

/// A fee of `PaiaFees`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaFee {
    pub(crate) amount: Option<String>,
    pub(crate) date: Option<String>,
    pub(crate) about: Option<String>,
    pub(crate) item: Option<String>,
    pub(crate) edition: Option<String>,
    pub(crate) feetype: Option<String>,
    pub(crate) feetypeid: Option<String>,
    pub(crate) feeid: Option<String>,
}

/// Error response, e.g. `{"code":401,"error":"invalid_grant","error_description":"..."}`
#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct PaiaErrorResponse {
    pub(crate) error: String,
    pub(crate) code: Option<u16>,
    pub(crate) error_description: Option<String>,
    pub(crate) error_uri: Option<String>,
}

/// Body of `POST core/{patron}/renew`
#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct PaiaRenewRequest {
    pub(crate) doc: Vec<PaiaRenewRequestItem>,
}

#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct PaiaRenewRequestItem {
    pub(crate) item: String,
}
