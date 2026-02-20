#![no_main]
use bumpalo::Bump;
use diffable_arguments::{DiffableArguments, Entry};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 2 {
        return;
    }

    let bump = Bump::new();
    let tag = data[0] % 5;

    match tag {
        0 => {
            if data.len() < 5 {
                return;
            }
            let val = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
            let diffable = DiffableArguments {
                static_segments: &["prefix_", "_suffix"],
                dynamic_segments: bump.alloc_with(|| [Entry::U32(val)]),
            };
            let result = diffable.to_bump_str(&bump);
            assert_eq!(&*result, format!("prefix_{val}_suffix"));
        }
        1 => {
            if data.len() < 5 {
                return;
            }
            let val = i32::from_le_bytes([data[1], data[2], data[3], data[4]]);
            let diffable = DiffableArguments {
                static_segments: &["before", "after"],
                dynamic_segments: bump.alloc_with(|| [Entry::I32(val)]),
            };
            let result = diffable.to_bump_str(&bump);
            let result_str: &str = &result;
            assert!(result_str.starts_with("before"));
            assert!(result_str.ends_with("after"));
        }
        2 => {
            let val = data[1] > 127;
            let diffable = DiffableArguments {
                static_segments: &["is_", "!"],
                dynamic_segments: bump.alloc_with(|| [Entry::Bool(val)]),
            };
            let result = diffable.to_bump_str(&bump);
            let expected = format!("is_{}!", val);
            assert_eq!(&*result, expected);
        }
        3 => {
            if data.len() < 9 {
                return;
            }
            let v1 = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
            let v2 = i32::from_le_bytes([data[5], data[6], data[7], data[8]]);
            let diffable = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| [Entry::U32(v1), Entry::I32(v2)]),
            };
            let result = diffable.to_bump_str(&bump);
            let result_str: &str = &result;
            assert!(result_str.starts_with("a"));
            assert!(result_str.ends_with("c"));
            assert!(result_str.contains("b"));
        }
        4 => {
            let d1 = DiffableArguments {
                static_segments: &["hello"],
                dynamic_segments: &[],
            };
            let d2 = DiffableArguments {
                static_segments: &["hello"],
                dynamic_segments: &[],
            };
            assert_eq!(d1, d2);

            if data.len() >= 5 {
                let val = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
                let d3 = DiffableArguments {
                    static_segments: &["", ""],
                    dynamic_segments: bump.alloc_with(|| [Entry::U32(val)]),
                };
                let d4 = DiffableArguments {
                    static_segments: &["", ""],
                    dynamic_segments: bump.alloc_with(|| [Entry::U32(val)]),
                };
                assert_eq!(d3, d4);
            }
        }
        _ => {}
    }
});
