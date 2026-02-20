#![no_main]
use bumpalo::collections::Vec as BumpVec;
use bumpalo::Bump;
use diffable_arguments::Writable;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() < 1 {
        return;
    }
    let bump = Bump::new();

    let tag = data[0] % 12;
    match tag {
        0 => {
            if data.len() < 2 {
                return;
            }
            let val = data[1];
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        1 => {
            if data.len() < 3 {
                return;
            }
            let val = u16::from_le_bytes([data[1], data[2]]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        2 => {
            if data.len() < 5 {
                return;
            }
            let val = u32::from_le_bytes([data[1], data[2], data[3], data[4]]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        3 => {
            if data.len() < 9 {
                return;
            }
            let val = u64::from_le_bytes([
                data[1], data[2], data[3], data[4], data[5], data[6], data[7], data[8],
            ]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        4 => {
            if data.len() < 17 {
                return;
            }
            let val = u128::from_le_bytes([
                data[1], data[2], data[3], data[4], data[5], data[6], data[7], data[8],
                data[9], data[10], data[11], data[12], data[13], data[14], data[15], data[16],
            ]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        5 => {
            if data.len() < 9 {
                return;
            }
            let val = usize::from_le_bytes([
                data[1], data[2], data[3], data[4], data[5], data[6], data[7], data[8],
            ]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        6 => {
            if data.len() < 2 {
                return;
            }
            let val = data[1] as i8;
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        7 => {
            if data.len() < 3 {
                return;
            }
            let val = i16::from_le_bytes([data[1], data[2]]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        8 => {
            if data.len() < 5 {
                return;
            }
            let val = i32::from_le_bytes([data[1], data[2], data[3], data[4]]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        9 => {
            if data.len() < 9 {
                return;
            }
            let val = i64::from_le_bytes([
                data[1], data[2], data[3], data[4], data[5], data[6], data[7], data[8],
            ]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        10 => {
            if data.len() < 17 {
                return;
            }
            let val = i128::from_le_bytes([
                data[1], data[2], data[3], data[4], data[5], data[6], data[7], data[8],
                data[9], data[10], data[11], data[12], data[13], data[14], data[15], data[16],
            ]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        11 => {
            if data.len() < 9 {
                return;
            }
            let val = isize::from_le_bytes([
                data[1], data[2], data[3], data[4], data[5], data[6], data[7], data[8],
            ]);
            let mut vec = BumpVec::new_in(&bump);
            val.write(&mut vec);
            let result = std::str::from_utf8(&vec).unwrap();
            assert_eq!(result, format!("{}", val));
        }
        _ => {}
    }
});
