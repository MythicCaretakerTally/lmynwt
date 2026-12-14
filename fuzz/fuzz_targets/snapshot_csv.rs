#![no_main]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh

use libfuzzer_sys::fuzz_target;
use tenorquant_data::{AsOf, CloseId, parse_snapshot_csv};

fuzz_target!(|text: &str| {
    if let Ok(close) = CloseId::new("FUZZ") {
        let as_of = AsOf {
            date: tenorquant_core::Date::EPOCH,
            close,
        };
        let _ = parse_snapshot_csv(text, text, as_of, "fuzz");
    }
});
