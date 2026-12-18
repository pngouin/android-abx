//! Peak heap and allocation count on hostile documents.
//!
//! `cargo test --release --features xml --test memory -- --report 32` prints the
//! figures for 32 MiB documents without checking them.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::io::sink;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use android_abx::{
    AbxError, AbxStreamParser, Limit, XmlToAbxLimits, xml_to_abx, xml_to_abx_with_limits,
};

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

fn count_alloc(size: usize) {
    let live = LIVE.fetch_add(size, Relaxed) + size;
    PEAK.fetch_max(live, Relaxed);
    ALLOCS.fetch_add(1, Relaxed);
}

// SAFETY: every call is forwarded unchanged to `System`.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            count_alloc(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }

    // Counts both blocks as live, as a copying realloc needs.
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, layout, new_size) };
        if !q.is_null() {
            count_alloc(new_size);
            LIVE.fetch_sub(layout.size(), Relaxed);
        }
        q
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn generate(shape: &str, size: usize) -> String {
    let (open, close) = match shape {
        "attrs" | "attrvals" => ("<r ", "/>"),
        "deep" => ("", ""),
        _ => ("<r>", "</r>"),
    };
    let mut xml = String::with_capacity(size + 64);
    xml.push_str(open);
    let mut n = 0u64;
    while xml.len() < size - 64 {
        match shape {
            "tags" => xml.push_str("<a/>"),
            "pairs" => xml.push_str("<a></a>"),
            "attrs" => write!(xml, "a{n}=\"\" ").unwrap(),
            "attrvals" => write!(xml, "a{n}=\"v\" ").unwrap(),
            "names" => write!(xml, "<n{n}/>").unwrap(),
            "deep" => xml.push_str("<a>"),
            _ => unreachable!("unknown shape {shape}"),
        }
        n += 1;
    }
    xml.push_str(close);
    xml
}

const MIB: usize = 1024 * 1024;
const OUTPUT_LIMIT: usize = MIB;

fn run(mode: &str, xml: &str) -> Result<(), AbxError> {
    let limits = XmlToAbxLimits::default();
    let limits = match mode {
        "convert" => return xml_to_abx(xml).map(drop),
        "sink" => limits,
        "max_attributes" => limits.max_attributes_per_element(1000),
        "max_depth" => limits.max_depth(100),
        "max_output" => {
            let mut out = Vec::new();
            let limits = limits.max_output_bytes(OUTPUT_LIMIT as u64);
            let result = xml_to_abx_with_limits(xml, &mut out, &limits).map(drop);
            assert!(out.len() <= OUTPUT_LIMIT);
            return result;
        }
        _ => unreachable!("unknown mode {mode}"),
    };
    xml_to_abx_with_limits(xml, sink(), &limits).map(drop)
}

// Mode, shape, maximum peak heap in bytes for a 4 MiB document.
const BUDGETS: &[(&str, &str, usize)] = &[
    ("convert", "tags", 13 * MIB),
    ("sink", "tags", 64 * 1024),
    ("max_output", "tags", 12 * MIB),
    ("convert", "pairs", 7 * MIB),
    ("sink", "pairs", 64 * 1024),
    ("max_output", "pairs", 12 * MIB),
    ("convert", "attrs", 32 * MIB),
    ("sink", "attrs", 24 * MIB),
    ("max_attributes", "attrs", MIB),
    ("max_output", "attrs", 12 * MIB),
    ("convert", "attrvals", 32 * MIB),
    ("sink", "attrvals", 24 * MIB),
    ("max_attributes", "attrvals", MIB),
    ("max_output", "attrvals", 12 * MIB),
    ("convert", "names", 32 * MIB),
    ("sink", "names", 8 * MIB),
    ("max_output", "names", 12 * MIB),
    ("convert", "deep", 32 * MIB),
    ("sink", "deep", 26 * MIB),
    ("max_depth", "deep", 64 * 1024),
    ("max_output", "deep", 12 * MIB),
];
const MAX_ALLOCS: usize = 1000;

// One allocation per name and one per value, plus buffer growth: attributes must not be
// parsed again after each refill.
fn check_large_tag_decoding() -> bool {
    let xml = generate("attrvals", MIB);
    let attributes = xml.matches('=').count();
    let data = xml_to_abx(&xml).unwrap();

    ALLOCS.store(0, Relaxed);
    let mut parser = AbxStreamParser::new(data.as_slice()).unwrap();
    while parser.next_event().unwrap().is_some() {}
    let allocs = ALLOCS.load(Relaxed);

    println!(
        "decode\tattrvals\t{}\t{attributes} attributes\t{allocs}",
        data.len()
    );
    let ok = allocs <= 2 * attributes + MAX_ALLOCS;
    if !ok {
        eprintln!("decode attrvals: {allocs} allocations for {attributes} attributes");
    }
    ok
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip_while(|a| a != "--report").skip(1);
    let report: Option<usize> = args.next().map(|mib| mib.parse().expect("size in MiB"));
    let size = report.unwrap_or(4) * MIB;

    let mut failed = false;
    println!("mode\tshape\tinput_B\tpeak_B\tallocs");
    let mut document = ("", String::new());
    for &(mode, shape, max_peak) in BUDGETS {
        if document.0 != shape {
            document = (shape, generate(shape, size));
        }
        let xml = &document.1;

        let live = LIVE.load(Relaxed);
        PEAK.store(live, Relaxed);
        ALLOCS.store(0, Relaxed);
        let result = run(mode, xml);
        let peak = PEAK.load(Relaxed) - live;
        let allocs = ALLOCS.load(Relaxed);
        println!("{mode}\t{shape}\t{}\t{peak}\t{allocs}", xml.len());

        let expected = match mode {
            "max_attributes" => Some(Limit::AttributesPerElement),
            "max_depth" => Some(Limit::Depth),
            "max_output" => Some(Limit::OutputBytes),
            _ => None,
        };
        match (result, expected) {
            (Ok(()), None) => {}
            (Err(AbxError::LimitExceeded { limit, .. }), Some(l)) if limit == l => {}
            (result, _) => {
                eprintln!("{mode} {shape}: unexpected result {result:?}");
                failed = true;
            }
        }
        if report.is_none() && (peak > max_peak || allocs > MAX_ALLOCS) {
            eprintln!("{mode} {shape}: over budget ({max_peak} B, {MAX_ALLOCS} allocations)");
            failed = true;
        }
    }
    failed |= !check_large_tag_decoding();
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
