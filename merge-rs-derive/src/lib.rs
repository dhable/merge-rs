use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Field, Ident, LitBool, LitStr, Token};

const ATTR_NAME: &str = "merge_field";

#[derive(Debug)]
struct MergeField {
    ident: Option<Ident>,
    strategy: Option<String>,
    skip: bool,
}

impl MergeField {
    fn from_field(field: &Field) -> syn::Result<Self> {
        let mut strategy = None;
        let mut skip = None;
        for attr in &field.attrs {
            if !attr.path().is_ident(ATTR_NAME) {
                continue;
            }
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    if skip.is_some() {
                        return Err(meta.error("duplicate `skip` option"));
                    }
                    skip = Some(if meta.input.peek(Token![=]) {
                        meta.value()?.parse::<LitBool>()?.value
                    } else {
                        true
                    });
                    Ok(())
                } else if meta.path.is_ident("strategy") {
                    if strategy.is_some() {
                        return Err(meta.error("duplicate `strategy` option"));
                    }
                    strategy = Some(meta.value()?.parse::<LitStr>()?.value());
                    Ok(())
                } else {
                    Err(meta.error("unknown `merge_field` option, expected `skip` or `strategy`"))
                }
            })?;
        }
        Ok(Self {
            ident: field.ident.clone(),
            strategy,
            skip: skip.unwrap_or(false),
        })
    }
}

fn parse_fields(input: &DeriveInput) -> syn::Result<Vec<MergeField>> {
    let data = match &input.data {
        Data::Struct(data) => data,
        Data::Enum(_) | Data::Union(_) => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "`Merge` and `MergeMut` can only be derived for structs",
            ));
        }
    };

    let mut fields = vec![];
    let mut errors: Option<syn::Error> = None;
    for field in &data.fields {
        match MergeField::from_field(field) {
            Ok(field) => fields.push(field),
            Err(e) => match &mut errors {
                Some(errors) => errors.combine(e),
                None => errors = Some(e),
            },
        }
    }
    match errors {
        Some(e) => Err(e),
        None => Ok(fields),
    }
}

type FieldGenFn = fn(MergeField, proc_macro2::TokenStream) -> Option<proc_macro2::TokenStream>;
type TraitGenFn = fn(Ident, Vec<proc_macro2::TokenStream>) -> proc_macro2::TokenStream;

fn gen_field_lines(
    fields: Vec<MergeField>,
    gen_field: FieldGenFn,
) -> Vec<proc_macro2::TokenStream> {
    let mut res = vec![];
    for (idx, field) in fields.into_iter().enumerate() {
        let field_token = match &field.ident {
            Some(field_name) => quote! { #field_name },
            None => {
                let idx = syn::Index::from(idx);
                quote! { #idx }
            }
        };
        if let Some(field) = gen_field(field, field_token) {
            res.push(field);
        }
    }
    res
}

fn do_derive(
    input: TokenStream,
    gen_field: FieldGenFn,
    gen_trait: TraitGenFn,
) -> TokenStream {
    let parsed = parse_macro_input!(input as DeriveInput);
    match parse_fields(&parsed) {
        Err(e) => e.to_compile_error(),
        Ok(fields) => gen_trait(parsed.ident, gen_field_lines(fields, gen_field)),
    }.into()
}

#[proc_macro_derive(MergeMut, attributes(merge_field))]
pub fn derive_merge_mut(input: TokenStream) -> TokenStream {
    do_derive(
        input,
        |field, field_token| {
            match field.strategy {
                _ if field.skip => None,
                None => Some(quote! {
                    self.#field_token.merge_mut(&other.#field_token)?;
                }),
                Some(strategy) => {
                    let strategy_fn = Ident::new(&strategy, Span::call_site());
                    Some(quote! {
                        #strategy_fn(&mut self.#field_token, &other.#field_token); // TODO: bug here?
                    })
                }
            }
        },
        |target, fields| {
            quote! {
                impl MergeMut for #target {
                    fn merge_mut(&mut self, other: &Self) -> Result<(), Box<dyn std::error::Error>> {
                        #(#fields)*
                        Ok(())
                    }
                }
            }
        })
}

#[proc_macro_derive(Merge, attributes(merge_field))]
pub fn derive_merge(input: TokenStream) -> TokenStream {
    do_derive(
        input,
        |field, field_token| {
            match field.strategy {
                _ if field.skip => Some(quote! {
                    #field_token: self.#field_token.clone(),
                }),
                None => Some(quote! {
                    #field_token: self.#field_token.merge(&other.#field_token)?,
                }),
                Some(strategy) => {
                    let strategy_fn = Ident::new(&strategy, Span::call_site());
                    Some(quote! {
                        #field_token: #strategy_fn(&self.#field_token, &other.#field_token)?,
                    })
                }
            }
        },
        |target, fields| {
            quote! {
                impl Merge for #target {
                    fn merge(&self, other: &Self) -> Result<Self, Box<dyn std::error::Error>> where Self: Sized {
                        Ok(Self {
                            #(#fields)*
                        })
                    }
                }
            }
        },
    )
}
