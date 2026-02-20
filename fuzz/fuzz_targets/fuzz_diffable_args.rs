#![no_main]
use bumpalo::Bump;
use diffable_arguments::{DiffableArguments, Entry};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 2 {
        return;
    }

    let bump = Bump::new();
    let num_dynamic = (data[0] % 4) as usize;
    if data.len() < 1 + num_dynamic + 1 {
        return;
    }

    let mut entries: Vec<Entry> = Vec::new();
    let mut expected_parts: Vec<String> = Vec::new();

    let static_segments: &[&str] = match num_dynamic {
        0 => &["hello"],
        1 => &["a", "b"],
        2 => &["x", "y", "z"],
        3 => &["p", "q", "r", "s"],
        _ => return,
    };

    for i in 0..num_dynamic {
        let idx = 1 + i;
        if idx >= data.len() {
            return;
        }
        let tag = data[idx] % 4;
        match tag {
            0 => {
                if idx + 4 >= data.len() {
                    return;
                }
                let val = u32::from_le_bytes([
                    data[idx + 1],
                    data[idx + 2],
                    data[idx + 3],
                    data[idx + 4],
                ]);
                entries.push(Entry::U32(val));
                expected_parts.push(format!("{}", val));
            }
            1 => {
                if idx + 4 >= data.len() {
                    return;
                }
                let val = i32::from_le_bytes([
                    data[idx + 1],
                    data[idx + 2],
                    data[idx + 3],
                    data[idx + 4],
                ]);
                entries.push(Entry::I32(val));
                expected_parts.push(format!("{}", val));
            }
            2 => {
                entries.push(Entry::Bool(data[idx] > 127));
                expected_parts.push(if data[idx] > 127 {
                    "true".to_string()
                } else {
                    "false".to_string()
                });
            }
            3 => {
                let s = "test";
                let bump_s = bumpalo::format!(in &bump, "{}", s).into_bump_str();
                entries.push(Entry::Str(bump_s));
                expected_parts.push(s.to_string());
            }
            _ => return,
        }
    }

    let diffable = DiffableArguments {
        static_segments,
        dynamic_segments: bump.alloc_slice_fill_iter(entries.into_iter()),
    };

    let result = diffable.to_bump_str(&bump);
    let result_str: &str = &result;

    let mut expected = String::new();
    for (i, static_seg) in static_segments.iter().enumerate() {
        expected.push_str(static_seg);
        if i < num_dynamic {
            expected.push_str(&expected_parts[i]);
        }
    }

    assert_eq!(result_str, expected);
});
