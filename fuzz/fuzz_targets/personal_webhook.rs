#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = monobank_personal::Webhook::parse(data);
});
