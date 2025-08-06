use proc_macro::TokenStream;
use quote::quote;
use syn::{
    LitStr, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
};

use crate::spec::ColorSpec;

extern crate proc_macro;
mod spec;

macro_rules! format_internal {
    ($f1:ident, $f2:ident) => {
        #[proc_macro]
        pub fn $f1(stream: TokenStream) -> TokenStream {
            let Data { mut literal, args } = parse_macro_input!(stream as Data);
            let span = literal.span();
            let value = literal.value();
            let specs = match parse_specs(&value) {
                Ok(specs) => specs,
                Err(err) => return syn::Error::new(span, err).into_compile_error().into(),
            };
            literal = LitStr::new(&replace_all_specs(&value, specs), literal.span());
            quote!($f2!(#literal, #args)).into()
        }
    };
}

format_internal!(println_colored, println);
format_internal!(format_colored, format);
format_internal!(format_args_colored, format_args);

fn parse_specs(literal: &str) -> Result<Vec<ColorSpec>, &'static str> {
    let mut spec_index = None;
    let mut specs = vec![];
    for (index, ch) in literal.char_indices() {
        match ch {
            '{' if spec_index.is_none() => spec_index = Some(index),
            '}' if spec_index.is_some() => {
                let range = spec_index.take().unwrap()..index + 1;
                if let Some(spec) = ColorSpec::parse(&literal, range)? {
                    specs.push(spec);
                }
            }
            '{' | '}' => Err("Mismatched curly braces")?,
            _ => {}
        }
    }
    if spec_index.is_none() {
        Ok(specs)
    } else {
        Err("Mismatched curly braces")
    }
}

fn replace_all_specs(literal: &str, specs: Vec<ColorSpec>) -> String {
    let mut result = String::from("\x1B[0m");
    let mut prev_end = 0;
    let mut should_clean = false;
    for spec in specs {
        result.push_str(&literal[prev_end..spec.range.start]);
        result.push_str(if spec.fg.is_none() && spec.bg.is_none() {
            should_clean = false;
            "\x1B[0"
        } else {
            if should_clean {
                "\x1B[0m\x1B["
            } else {
                should_clean = true;
                "\x1B["
            }
        });
        let w = spec
            .bg
            .inspect(|bg| result.push_str(&bg.to_bg_str()))
            .is_some();
        spec.fg.inspect(|fg| {
            w.then(|| result.push(';'));
            result.push_str(&fg.to_fg_str())
        });
        result.push('m');
        prev_end = spec.range.end;
    }
    result.push_str(&literal[prev_end..]);
    should_clean.then(|| result.push_str("\x1B[0m"));
    result
}

struct Data {
    literal: LitStr,
    args: Punctuated<proc_macro2::TokenStream, Token![,]>,
}

impl Parse for Data {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            literal: input.parse()?,
            args: if input.is_empty() {
                Punctuated::new()
            } else {
                input.parse::<Token![,]>()?;
                input.parse_terminated(|x| x.parse(), Token![,])?
            },
        })
    }
}
