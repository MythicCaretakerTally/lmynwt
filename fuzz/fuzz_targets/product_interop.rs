#![no_main]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh

use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    tenorquant_fuzz::fuzz_product_interop(text);
});
