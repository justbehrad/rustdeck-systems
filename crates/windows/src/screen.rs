//! Brightness and other screen settings through documented display functions.
use crate::Reading;
use serde_json::Value;

pub(super) fn read(_id: &str) -> Result<Reading, String> {
    Err("3: Unknown setting".into())
}

pub(super) fn write(_id: &str, _value: &Value) -> Result<(), String> {
    Err("3: Unknown setting".into())
}
