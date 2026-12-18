#![no_main]

use android_abx::{AbxError, Limit, XmlToAbxLimits, abx_events, xml_to_abx_with_limits};
use libfuzzer_sys::fuzz_target;

const MAX_OUTPUT: u64 = 256;

fuzz_target!(|xml: &str| {
    let limits = XmlToAbxLimits::default()
        .max_elements(16)
        .max_attributes_per_element(4)
        .max_depth(4)
        .max_name_bytes(16)
        .max_output_bytes(MAX_OUTPUT);

    let mut out = Vec::new();
    let result = xml_to_abx_with_limits(xml, &mut out, &limits).map(drop);
    assert!(out.len() as u64 <= MAX_OUTPUT);

    let unlimited = xml_to_abx_with_limits(xml, Vec::new(), &XmlToAbxLimits::default());
    match result {
        Ok(()) => {
            abx_events(&out).expect("output must parse back");
            assert_eq!(unlimited.expect("no limits must also succeed"), out);
        }
        Err(AbxError::LimitExceeded { limit, max }) => {
            if limit == Limit::OutputBytes {
                assert_eq!(max, MAX_OUTPUT);
            }
            if let Ok(full) = unlimited {
                assert!(full.starts_with(&out));
            }
        }
        Err(_) => assert!(unlimited.is_err()),
    }
});
