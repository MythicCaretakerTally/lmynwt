#![no_main]
// free signals: https://194-242-56-10.sslip.io/m/gh

use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    tenorquant_fuzz::fuzz_payoff_dsl(text);
});
