use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{parse_macro_input, DeriveInput, Generics, Ident};

fn gen_field_merge_mut_stmts<'a>(
    fields: &'a [super::MergeField],
) -> impl Iterator<Item = proc_macro2::TokenStream> + 'a {
    let fields = fields.iter();
    fields.filter_map(|field| {
        let member = &field.member;
        match &field.strategy {
            // Regardless of the strategy, if the field is flagged as skip then
            // do not add a `.merge_mut()` call.
            _ if field.skip => None,
            // Next, use the strategy function if one is defined and allow it to
            // override the type's `MergeMut` implementation if one exists.
            Some(strategy_fn) => Some(quote_spanned! { strategy_fn.span() =>
                let () = #strategy_fn(&mut self.#member, &other.#member)?;
            }),
            // Default behavior is to call the type's `MergeMut` implementation to
            // handle the merging.
            None => Some(quote_spanned! { member.span() =>
                ::merge_rs::MergeMut::merge_mut(&mut self.#member, &other.#member)?;
            }),
        }
    })
}

fn gen_merge_mut_trait(
    ident: &Ident,
    generics: &mut Generics,
    fields: &[super::MergeField],
) -> proc_macro2::TokenStream {
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let fields = gen_field_merge_mut_stmts(fields);
    quote! {
        impl #impl_generics ::merge_rs::MergeMut for #ident #ty_generics #where_clause {
            fn merge_mut(&mut self, other: &Self) -> std::result::Result<(), Box<dyn std::error::Error>> {
                #(#fields)*
                Ok(())
            }
        }
    }
}

pub fn do_derive_merge_mut(input: TokenStream) -> TokenStream {
    let mut parsed = parse_macro_input!(input as DeriveInput);
    match super::parse_fields(&parsed) {
        Err(e) => e.to_compile_error(),
        Ok(fields) => gen_merge_mut_trait(&parsed.ident, &mut parsed.generics, &fields),
    }
    .into()
}
