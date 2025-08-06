use std::borrow::Cow;

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    LitStr,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

use crate::spec::Spec;

extern crate proc_macro;
mod spec;

macro_rules! format_internal {
    ($f1:ident, $f2:ident) => {
        #[proc_macro]
        pub fn $f1(stream: TokenStream) -> TokenStream {
            let Data { literal, rest } = parse_macro_input!(stream as Data);
            let literal = LitStr::new(match &replace_all_specs(&literal.value()) {
                Ok(new) => new,
                Err(err) => return syn::Error::new_spanned(literal, err).into_compile_error().into(),
            }, literal.span());
            quote!($f2!(#literal #rest)).into()
        }
    };
}

format_internal!(println_colored, println);
format_internal!(eprintln_colored, eprintln);

format_internal!(print_colored, print);
format_internal!(eprint_colored, eprint);

format_internal!(format_colored, format);
format_internal!(format_args_colored, format_args);

type Error = Cow<'static, str>;
type Result<T> = std::result::Result<T, Error>;

fn replace_all_specs(literal: &str) -> Result<String> {
    let mut result = if cfg!(not(feature = "no-color")) {
        "\x1B[0m".into()
    } else {
        String::new()
    };
    let mut prev_end = 0;
    let mut should_clean = false;
    for spec in Spec::iter(literal) {
        let spec = spec?;
        result.push_str(&literal[prev_end..spec.range.start]);
        if cfg!(not(feature = "no-color")) {
            result.push_str(
                if spec.fg.is_none() && spec.bg.is_none() && spec.style.is_none() {
                    should_clean = false;
                    "\x1B[0"
                } else {
                    if should_clean {
                        "\x1B[0m\x1B["
                    } else {
                        should_clean = true;
                        "\x1B["
                    }
                },
            );
            let mut written = false;
            if let Some(style) = spec.style {
                result.push(style);
                written = true;
            }
            if let Some(fg) = spec.fg {
                written.then(|| result.push(';'));
                result.push_str(&fg.to_fg_str());
                written = true;
            }
            if let Some(bg) = spec.bg {
                written.then(|| result.push(';'));
                result.push_str(&bg.to_bg_str());
            }
            result.push('m');
        }
        prev_end = spec.range.end;
    }
    result.push_str(&literal[prev_end..]);
    if cfg!(not(feature = "no-color")) && should_clean {
        result.push_str("\x1B[0m");
    }
    Ok(result)
}

struct Data {
    literal: LitStr,
    rest: proc_macro2::TokenStream,
}

impl Parse for Data {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            literal: input.parse()?,
            rest: input.parse()?,
        })
    }
}
