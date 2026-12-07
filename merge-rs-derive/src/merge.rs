use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{parse_macro_input, DeriveInput, Generics, Ident};

fn gen_field_merge_stmts<'a>(
    fields: &'a [super::MergeField],
) -> impl Iterator<Item = proc_macro2::TokenStream> + 'a {
    let fields = fields.iter();
    fields.map(|field| {
        let member = &field.member;
        match &field.strategy {
            // If the field is flagged as skip then do not add a `.merge()` call
            //  for the field. `Merge`'s contract states a new object is returned
            // so we need to clone the field instead.
            _ if field.skip => quote! { #member: self.#member.clone(), },
            // Next, use the strategy function if one is defined and allow it to
            // override the type's `Merge` implementation if one exists.
            Some(strategy_fn) => {
                quote_spanned! { strategy_fn.span() =>
                    #member: #strategy_fn(&self.#member, &other.#member)?,
                }
            }
            // Default behavior is to call the type's `Merge` implementation to handle
            // the merging.
            None => quote_spanned! { member.span() =>
                #member: ::merge_rs::Merge::merge(&self.#member, &other.#member)?,
            },
        }
    })
}

fn gen_merge_trait(
    ident: &Ident,
    generics: &mut Generics,
    fields: &[super::MergeField],
) -> proc_macro2::TokenStream {
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let fields = gen_field_merge_stmts(fields);
    quote! {
        impl #impl_generics ::merge_rs::Merge for #ident #ty_generics #where_clause {
            fn merge(&self, other: &Self) -> std::result::Result<Self, Box<dyn std::error::Error>> where Self: Sized {
                Ok(Self {
                    #(#fields)*
                })
            }
        }
    }
}

pub fn do_derive_merge(input: TokenStream) -> TokenStream {
    let mut parsed = parse_macro_input!(input as DeriveInput);
    match super::parse_fields(&parsed) {
        Err(e) => e.to_compile_error(),
        Ok(fields) => gen_merge_trait(&parsed.ident, &mut parsed.generics, &fields),
    }
    .into()
}
