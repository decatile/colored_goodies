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

#[proc_macro]
pub fn println_colored(stream: TokenStream) -> TokenStream {
    let stream = format_args_colored(parse_macro_input!(stream as Struct));
    quote!(println!("{}", #stream)).into()
}

#[proc_macro]
pub fn format_colored(stream: TokenStream) -> TokenStream {
    let stream = format_args_colored(parse_macro_input!(stream as Struct));
    quote!(format!("{}", #stream)).into()
}

fn format_args_colored(data: Struct) -> proc_macro2::TokenStream {
    let span = data.literal.span();
    match format_internal(data) {
        Ok(stream) => stream,
        Err(err) => syn::Error::new(span, err).into_compile_error().into(),
    }
}

fn format_internal(
    Struct { literal, args }: Struct,
) -> Result<proc_macro2::TokenStream, &'static str> {
    let value = literal.value();
    let specs = parse_specs(&value)?;
    let literal = LitStr::new(&replace_all_specs(&value, specs), literal.span());
    Ok(quote!(format_args!(#literal, #args)))
}

fn parse_specs(literal: &str) -> Result<Vec<ColorSpec>, &'static str> {
    let mut spec_index = None;
    let mut specs = Vec::new();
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
    let mut prev_spec = ColorSpec {
        fg: None,
        bg: None,
        range: 0..0,
    };
    let mut should_clean = false;
    for spec in specs {
        result.push_str(&literal[prev_spec.range.end..spec.range.start]);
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
        prev_spec = spec;
    }
    result.push_str(&literal[prev_spec.range.end..]);
    should_clean.then(|| result.push_str("\x1B[0m"));
    result
}

struct Struct {
    literal: LitStr,
    args: Punctuated<proc_macro2::TokenStream, Token![,]>,
}

impl Parse for Struct {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let literal = input.parse()?;
        if input.is_empty() {
            return Ok(Self {
                literal,
                args: Punctuated::new(),
            });
        }
        input.parse::<Token![,]>()?;
        let args = input.parse_terminated(|x| x.parse(), Token![,])?;
        Ok(Self { literal, args })
    }
}
