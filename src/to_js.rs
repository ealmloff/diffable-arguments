use crate::{DiffableArguments, Entry};
use js_sys::JsString;
use sledgehammer_bindgen::bindgen;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(inline_js = r#"
export function takes_string(s) {}
export function takes_string2(s) {}

export class DiffableBase {
    constructor() {
        this.current_text = "";
        this.cache = [];
    }

    take() {
        let temp = this.current_text;
        this.current_text = "";
        return temp;
    }
}
"#)]
extern "C" {
    #[wasm_bindgen]
    fn takes_string(s: JsString);

    #[wasm_bindgen]
    fn takes_string2(s: String);

    pub type DiffableBase;

    #[wasm_bindgen(method)]
    fn take(this: &DiffableBase) -> JsString;
}

#[bindgen]
mod js {
    #[extends(DiffableBase)]
    struct Channel;

    fn add_bool(n: u8) {
        "this.current_text+=$n$===0;"
    }

    fn add_num(n: u32) {
        "this.current_text+=$n$;"
    }

    fn add_str(str: &str<u16>) {
        "this.current_text+=$str$;"
    }

    fn add_static_str(id: u32) {
        "this.current_text+=this.cache[$id$];"
    }

    fn static_str(id: u32, str: &'static str<u16>) {
        "this.cache[$id$]=$str$;"
    }
}

fn set_static_str(channel: &mut Channel, id: u32, str: &'static str) {
    channel.static_str(id, str);
}

fn format_diffable_args(channel: &mut Channel, args: DiffableArguments) -> JsString {
    for (i, (static_seg, dynamic_seg)) in args
        .static_segments
        .iter()
        .zip(args.dynamic_segments.iter())
        .enumerate()
    {
        let i = i as u32;
        if !static_seg.is_empty() {
            set_static_str(channel, i, static_seg);
            channel.add_static_str(i);
        }
        match dynamic_seg {
            Entry::U32(n) => channel.add_num(*n),
            Entry::I32(i) => channel.add_num(*i as u32),
            Entry::Bool(n) => channel.add_bool(*n as u8),
            Entry::Str(s) => channel.add_str(s),
        }
    }
    let static_seg = unsafe {
        args.static_segments
            .get_unchecked(args.static_segments.len() - 1)
    };
    let last = args.static_segments.len() as u32;
    if !static_seg.is_empty() {
        set_static_str(channel, last, static_seg);
        channel.add_static_str(last);
    }
    channel.flush();
    let base: &DiffableBase = channel.js_channel().as_ref();
    base.take()
}

impl From<DiffableArguments<'_>> for JsString {
    fn from(val: DiffableArguments<'_>) -> Self {
        let mut channel = Channel::default();
        format_diffable_args(&mut channel, val)
    }
}
