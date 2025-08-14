#![allow(dead_code)]

extern crate proc_macro;

mod appender;
mod fmt;

use crate::{
    appender::{Appender, Finish},
    fmt::Format,
};
use proc_macro::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use std::borrow::Cow;
use syn::{
    Ident, LitStr, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
};

type Error = Cow<'static, str>;
type Result<T> = std::result::Result<T, Error>;
type DataArgs = Punctuated<proc_macro2::TokenStream, Token![,]>;

macro_rules! format_internal {
    ($name:ident $inner:ident) => {
        #[proc_macro]
        pub fn $name(stream: TokenStream) -> TokenStream {
            match parse_macro_input!(stream as Data) {
                Data::Some { literal, rest } => match replace_all_specs(&literal.value()) {
                    Ok(finish) => {
                        let content = process_finish(finish, literal, rest);
                        quote!($inner!(#content))
                    }
                    Err(err) => syn::Error::new_spanned(literal, err).into_compile_error(),
                }
                .into(),
                Data::None => quote!($inner!()).into(),
            }
        }
    };

    (fmt $name:ident $inner:ident) => {
        #[proc_macro]
        pub fn $name(stream: TokenStream) -> TokenStream {
            match parse_macro_input!(stream as DataFmt) {
                DataFmt::Some { fmt, literal, rest } => match replace_all_specs(&literal.value()) {
                    Ok(finish) => {
                        let content = process_finish(finish, literal, rest);
                        quote!($inner!(#fmt, #content))
                    }
                    Err(err) => syn::Error::new_spanned(literal, err).into_compile_error(),
                }
                .into(),
                DataFmt::None => quote!($inner!()).into(),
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
format_internal!(fmt write_colored write);
format_internal!(fmt writeln_colored writeln);

fn replace_all_specs(literal: &str) -> Result<Finish> {
    let mut result = appender::new(literal);
    for fmt in fmt::iter(literal) {
        result.append(fmt?);
    }
    Ok(result.finish())
}

fn process_finish(
    Finish { literal, values }: Finish,
    lit: LitStr,
    mut args: DataArgs,
) -> proc_macro2::TokenStream {
    let literal = quote_spanned!(lit.span() => #literal);
    if cfg!(feature = "runtime") {
        for (k, v) in values.unwrap() {
            let ident = format_ident!("{k}");
            args.push(quote! {
                #ident = if ::colored_goodies::control::SHOULD_COLORIZE.should_colorize() {
                    #v
                } else {
                    ""
                }
            });
        }
    }
    quote!(#literal, #args)
}

enum Data {
    Some { literal: LitStr, rest: DataArgs },
    None,
}

impl Parse for Data {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(if input.is_empty() {
            Self::None
        } else {
            Self::Some {
                literal: input.parse()?,
                rest: if input.is_empty() {
                    Default::default()
                } else {
                    input.parse::<Token![,]>()?;
                    input.parse_terminated(|i| i.parse(), Token![,])?
                },
            }
        })
    }
}

enum DataFmt {
    Some {
        fmt: Ident,
        literal: LitStr,
        rest: DataArgs,
    },
    None,
}

impl Parse for DataFmt {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(if input.is_empty() {
            Self::None
        } else {
            Self::Some {
                fmt: input.parse()?,
                literal: {
                    input.parse::<Token![,]>()?;
                    input.parse()?
                },
                rest: if input.is_empty() {
                    Default::default()
                } else {
                    input.parse::<Token![,]>()?;
                    input.parse_terminated(|i| i.parse(), Token![,])?
                },
            }
        })
    }
}
