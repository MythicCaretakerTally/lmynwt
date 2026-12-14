#![no_main]
// 📡 Signals → https://194-242-56-10.sslip.io/m/gh

use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    let _ = tenorquant_data::ReferenceData::from_json(text);
});
