use bumpalo::collections::Vec as BumpVec;
use bumpalo::Bump;
use core::slice;
use std::fmt::{Display, Formatter, Write};
use std::hint::black_box;

pub use arguments_macro::*;

#[cfg(feature = "web")]
mod to_js;

const fn min_size(slice: &'static [&'static str]) -> usize {
    let mut idx = 0;
    let mut size = 0;
    while idx < slice.len() {
        let s = slice[idx];
        size += s.len();
        idx += 1;
    }
    size
}

#[derive(Debug, Clone, Copy)]
pub struct DiffableArguments<'a> {
    pub static_segments: &'static [&'static str],
    pub dynamic_segments: &'a [Entry<'a>],
}

impl<'a> DiffableArguments<'a> {
    pub fn to_str(&self) -> Option<&'a str> {
        if let DiffableArguments {
            static_segments: ["", ""],
            dynamic_segments: [Entry::Str(s)],
        } = self
        {
            Some(s)
        } else {
            None
        }
    }

    pub fn to_bump_str(self, bump: &Bump) -> bumpalo::collections::String {
        let mut capacity = min_size(self.static_segments);
        for seg in self.dynamic_segments {
            capacity += match seg {
                Entry::U32(_) => 10,
                Entry::I32(_) => 11,
                Entry::Bool(true) => 4,
                Entry::Bool(false) => 5,
                Entry::Str(s) => s.len(),
            };
        }
        let mut bump_str =
            bumpalo::collections::String::with_capacity_in(capacity, bump);
        for (static_seg, dynamic_seg) in self
            .static_segments
            .iter()
            .zip(self.dynamic_segments.iter())
        {
            bump_str.write_str(static_seg).unwrap();
            match dynamic_seg {
                Entry::U32(u) => {
                    u.write(unsafe { bump_str.as_mut_vec() });
                }
                Entry::I32(i) => {
                    i.write(unsafe { bump_str.as_mut_vec() });
                }
                Entry::Bool(b) => match b {
                    true => {
                        bump_str.write_str("true").unwrap();
                    }
                    false => {
                        bump_str.write_str("false").unwrap();
                    }
                },
                Entry::Str(s) => bump_str.write_str(s).unwrap(),
            }
        }
        bump_str
            .write_str(self.static_segments.last().unwrap())
            .unwrap();
        bump_str
    }
}

#[test]
fn displays() {
    let bump = Bump::new();
    for num in 0..10000 {
        let diffable = DiffableArguments {
            static_segments: &["hello ", ", ", " welcome"],
            dynamic_segments: &[
                (&mut &"world").into_entry(&bump),
                (&mut &num).into_entry(&bump),
            ],
        };
        let bump = Bump::new();
        let string = diffable.to_bump_str(&bump);
        assert_eq!(string, format!("hello world, {num} welcome"));
    }
}

impl PartialEq for DiffableArguments<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.static_segments, other.static_segments)
            && self.dynamic_segments == other.dynamic_segments
    }
}

#[derive(Debug)]
pub enum Entry<'a> {
    U32(u32),
    I32(i32),
    Bool(bool),
    Str(&'a str),
}

pub trait IntoEntry<'a> {
    fn into_entry(self, bump: &'a Bump) -> Entry<'a>;
}

impl<'a, T: Display> IntoEntry<'a> for &T {
    #[inline(always)]
    fn into_entry(self, bump: &'a Bump) -> Entry<'a> {
        Entry::Str(bumpalo::format!(in bump, "{}", self).into_bump_str())
    }
}

impl<'a> IntoEntry<'a> for &mut &&'a str {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::Str(self)
    }
}

impl<'a> IntoEntry<'a> for &mut &u32 {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::U32(**self)
    }
}

impl<'a> IntoEntry<'a> for &mut &u16 {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::U32(**self as u32)
    }
}

impl<'a> IntoEntry<'a> for &mut &u8 {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::U32(**self as u32)
    }
}

impl<'a> IntoEntry<'a> for &mut &i32 {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::I32(**self)
    }
}

impl<'a> IntoEntry<'a> for &mut &i16 {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::I32(**self as i32)
    }
}

impl<'a> IntoEntry<'a> for &mut &i8 {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::I32(**self as i32)
    }
}

impl<'a> IntoEntry<'a> for &mut &bool {
    #[inline(always)]
    fn into_entry(self, _bump: &'a Bump) -> Entry<'a> {
        Entry::Bool(**self)
    }
}

impl PartialEq for Entry<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::U32(l0), Self::U32(r0)) => l0 == r0,
            (Self::I32(l0), Self::I32(r0)) => l0 == r0,
            (Self::Bool(l0), Self::Bool(r0)) => l0 == r0,
            (Self::Str(l0), Self::Str(r0)) => std::ptr::eq(*l0, *r0) || l0 == r0,
            _ => false,
        }
    }
}

#[test]
fn bench_num() {
    for x in [0, 100, 1000, 10000] {
        let y = black_box(x);
        let x = black_box(x);
        bench1(x, y);
        bench2(x, y);
    }
    #[inline(never)]
    fn bench1(x: u64, y: u64) {
        let mut bump = Bump::new();
        let static_segments = &["a", "b", "c", ""];
        for _ in 0..10000000 {
            let d1 = DiffableArguments {
                static_segments,
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            let d2 = DiffableArguments {
                static_segments,
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            black_box(d1 == d2);
            bump.reset()
        }
    }

    #[inline(never)]
    fn bench2(x: u64, y: u64) {
        let mut bump = Bump::new();
        for _ in 0..10000000 {
            let d1 = bumpalo::format!(in &bump, "a{}b{}c{}", x, y, 3).into_bump_str();
            let d2 = bumpalo::format!(in &bump, "a{}b{}c{}", x, y, 3).into_bump_str();
            black_box(d1 == d2);
            bump.reset();
        }
    }
}

#[test]
fn bench_str() {
    let mut y;
    for x in ["hello", "world", "this", "test"] {
        y = x;
        bench1(x, y);
        bench2(x, y);
    }
    #[inline(never)]
    fn bench1(x: &str, y: &str) {
        for _ in 0..1000000 {
            let bump = Bump::new();
            let d1 = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            let d2 = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            black_box(d1 == d2);
        }
    }

    #[inline(never)]
    fn bench2(x: &str, y: &str) {
        for _ in 0..1000000 {
            let bump = Bump::new();
            let d1 = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            let d2 = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            black_box(d1 == d2);
        }
    }
}

#[test]
fn bench_fmted() {
    struct Testing;
    impl Display for Testing {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write!(f, "hello")
        }
    }
    bench1(Testing, Testing);
    bench2(Testing, Testing);

    #[inline(never)]
    fn bench1(x: Testing, y: Testing) {
        for _ in 0..1000000 {
            let bump = Bump::new();
            let d1 = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            let d2 = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            black_box(d1 == d2);
        }
    }

    #[inline(never)]
    fn bench2(x: Testing, y: Testing) {
        for _ in 0..1000000 {
            let bump = Bump::new();
            let d1 = bumpalo::format!(in &bump, "a{}b{}c{}", x, y, 3).into_bump_str();
            let d2 = bumpalo::format!(in &bump, "a{}b{}c{}", x, y, 3).into_bump_str();
            black_box(d1 == d2);
        }
    }
}

#[test]
fn bench_write() {
    for x in 0..10 {
        bench1(x, x);
        bench2(x, x);
    }

    #[inline(never)]
    fn bench1(x: usize, y: usize) {
        for _ in 0..1000000 {
            let bump = Bump::new();
            let d = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            black_box(d.to_bump_str(&bump));
        }
    }

    #[inline(never)]
    fn bench2(x: usize, y: usize) {
        for _ in 0..1000000 {
            let bump = Bump::new();
            black_box(bumpalo::format!(in &bump, "a{}b{}c{}", x, y, 3));
        }
    }
}

#[test]
fn bench_write_fmted() {
    struct Testing;
    impl Display for Testing {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write!(f, "hello")
        }
    }
    bench1(Testing, Testing);
    bench2(Testing, Testing);

    #[inline(never)]
    fn bench1(x: Testing, y: Testing) {
        for _ in 0..10000000 {
            let bump = Bump::new();
            let d = DiffableArguments {
                static_segments: &["a", "b", "c"],
                dynamic_segments: bump.alloc_with(|| {
                    [
                        (&mut &x).into_entry(&bump),
                        (&mut &y).into_entry(&bump),
                        (&mut &3u64).into_entry(&bump),
                    ]
                }),
            };
            black_box(d.to_bump_str(&bump));
        }
    }

    #[inline(never)]
    fn bench2(x: Testing, y: Testing) {
        for _ in 0..10000000 {
            let bump = Bump::new();
            black_box(bumpalo::format!(in &bump, "a{}b{}c{}", x, y, 3));
        }
    }
}

pub trait Writable {
    fn write(self, into: &mut BumpVec<u8>);
}

static DIGIT_PAIRS: &[u8; 200] = b"\
    00010203040506070809\
    10111213141516171819\
    20212223242526272829\
    30313233343536373839\
    40414243444546474849\
    50515253545556575859\
    60616263646566676869\
    70717273747576777879\
    80818283848586878889\
    90919293949596979899";

#[inline(always)]
fn write_unsigned_to(mut n: u64, to: &mut BumpVec<u8>) {
    if n == 0 {
        to.push(b'0');
        return;
    }

    let len = digit_count_u64(n);
    to.reserve(len);
    let old_len = to.len();
    let ptr = to.as_mut_ptr();
    let mut pos = old_len + len;

    while n >= 100 {
        let rem = (n % 100) as usize * 2;
        n /= 100;
        pos -= 2;
        unsafe {
            ptr.add(pos).write(DIGIT_PAIRS[rem]);
            ptr.add(pos + 1).write(DIGIT_PAIRS[rem + 1]);
        }
    }

    if n >= 10 {
        let rem = n as usize * 2;
        pos -= 2;
        unsafe {
            ptr.add(pos).write(DIGIT_PAIRS[rem]);
            ptr.add(pos + 1).write(DIGIT_PAIRS[rem + 1]);
        }
    } else {
        pos -= 1;
        unsafe {
            ptr.add(pos).write(n as u8 + b'0');
        }
    }

    #[allow(clippy::uninit_vec)]
    unsafe {
        to.set_len(old_len + len);
    }
}

#[inline(always)]
fn write_signed_to(val: i64, to: &mut BumpVec<u8>) {
    if val < 0 {
        to.push(b'-');
        let abs = if val == i64::MIN {
            (i64::MAX as u64) + 1
        } else {
            (-val) as u64
        };
        write_unsigned_to(abs, to);
    } else {
        write_unsigned_to(val as u64, to);
    }
}

#[inline(always)]
fn digit_count_u64(n: u64) -> usize {
    if n < 10 { 1 }
    else if n < 100 { 2 }
    else if n < 1_000 { 3 }
    else if n < 10_000 { 4 }
    else if n < 100_000 { 5 }
    else if n < 1_000_000 { 6 }
    else if n < 10_000_000 { 7 }
    else if n < 100_000_000 { 8 }
    else if n < 1_000_000_000 { 9 }
    else if n < 10_000_000_000 { 10 }
    else if n < 100_000_000_000 { 11 }
    else if n < 1_000_000_000_000 { 12 }
    else if n < 10_000_000_000_000 { 13 }
    else if n < 100_000_000_000_000 { 14 }
    else if n < 1_000_000_000_000_000 { 15 }
    else if n < 10_000_000_000_000_000 { 16 }
    else if n < 100_000_000_000_000_000 { 17 }
    else if n < 1_000_000_000_000_000_000 { 18 }
    else if n < 10_000_000_000_000_000_000 { 19 }
    else { 20 }
}

macro_rules! write_unsized {
    ($t: ty) => {
        impl Writable for $t {
            #[inline(always)]
            fn write(self, to: &mut BumpVec<u8>) {
                write_unsigned_to(self as u64, to);
            }
        }
    };
}

macro_rules! write_sized {
    ($t: ty) => {
        impl Writable for $t {
            #[inline(always)]
            fn write(self, to: &mut BumpVec<u8>) {
                write_signed_to(self as i64, to);
            }
        }
    };
}

write_unsized!(u8);
write_unsized!(u16);
write_unsized!(u32);
write_unsized!(u64);
write_unsized!(u128);
write_unsized!(usize);

write_sized!(i8);
write_sized!(i16);
write_sized!(i32);
write_sized!(i64);
write_sized!(i128);
write_sized!(isize);
