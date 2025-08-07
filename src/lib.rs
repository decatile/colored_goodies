mod appender;
mod fmt;

use crate::{appender::Appender, fmt::Format};
use proc_macro::TokenStream;
use quote::quote;
use std::borrow::Cow;
use syn::{
    LitStr,
    parse::{Parse, ParseStream},
    parse_macro_input,
};
extern crate proc_macro;

type Error = Cow<'static, str>;
type Result<T> = std::result::Result<T, Error>;

macro_rules! format_internal {
    ($name:ident $inner:ident) => {
        #[proc_macro]
        pub fn $name(stream: TokenStream) -> TokenStream {
            match parse_macro_input!(stream as Data) {
                Data::Some { literal, rest } => {
                    let literal = match &replace_all_specs(&literal.value()) {
                        Ok(new) => LitStr::new(new, literal.span()),
                        Err(err) => return syn::Error::new_spanned(literal, err).into_compile_error().into(),
                    };
                    quote!($inner!(#literal #rest)).into()
                },
                Data::None => quote!($inner!()).into()
            }
        }
    };
}

format_internal!(println_colored println);
format_internal!(eprintln_colored eprintln);

format_internal!(print_colored print);
format_internal!(eprint_colored eprint);

format_internal!(format_colored format);
format_internal!(format_args_colored format_args);

fn replace_all_specs(literal: &str) -> Result<String> {
    let mut result = Appender::new(literal);
    for fmt in fmt::iter(literal) {
        result.append(fmt?);
    }
    Ok(result.finish())
}

enum Data {
    Some {
        literal: LitStr,
        rest: proc_macro2::TokenStream,
    },
    None,
}

impl Parse for Data {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(if input.is_empty() {
            Self::None
        } else {
            Self::Some {
                literal: input.parse()?,
                rest: input.parse()?,
            }
        })
    }
}
