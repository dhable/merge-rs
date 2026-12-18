use proc_macro::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::{spanned::Spanned, Generics, Ident};

use crate::{MergeField, MergeVariant, TraitTarget};

mod struct_impl {
    use super::*;

    fn gen_field_stmts<'a>(
        fields: &'a [MergeField],
    ) -> impl Iterator<Item = proc_macro2::TokenStream> + 'a {
        let fields = fields.iter();
        fields.map(|field| {
            let member = &field.member;
            match &field.strategy {
                // If the field is flagged as skip then do not add a `.merge()` call
                //  for the field. `Merge`'s contract states a new object is returned
                // so we need to clone the field instead.
                _ if field.skip => quote! { #member: self.#member.clone() },
                // Next, use the strategy function if one is defined and allow it to
                // override the type's `Merge` implementation if one exists.
                Some(strategy_fn) => {
                    quote_spanned! { strategy_fn.span() =>
                        #member: #strategy_fn(&self.#member, &other.#member)?
                    }
                }
                // Default behavior is to call the type's `Merge` implementation to handle
                // the merging.
                None => quote_spanned! { member.span() =>
                    #member: ::merge_rs::Merge::merge(&self.#member, &other.#member)?
                },
            }
        })
    }

    pub(super) fn gen_struct_impl(
        ident: Ident,
        generics: Generics,
        fields: &[MergeField],
    ) -> proc_macro2::TokenStream {
        let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
        let fields = gen_field_stmts(fields);
        quote! {
            #[automatically_derived]
            impl #impl_generics ::merge_rs::Merge for #ident #ty_generics #where_clause {
                fn merge(&self, other: &Self) -> std::result::Result<Self, Box<dyn std::error::Error>> where Self: Sized {
                    Ok(Self {
                        #(#fields),*
                    })
                }
            }
        }
    }
}

mod enum_impl {
    use super::*;

    fn gen_variant_stmt(
        self_ident: &Ident,
        rhs_ident: &Ident,
        MergeField {
            member,
            strategy,
            skip,
        }: &MergeField,
    ) -> proc_macro2::TokenStream {
        match strategy {
            // If the field is flagged as skip then do not add a `.merge()` call
            //  for the field. `Merge`'s contract states a new object is returned
            // so we need to clone the field instead.
            _ if *skip => quote! { #member: #self_ident.clone() },

            // Next, use the strategy function if one is defined and allow it to
            // override the type's `Merge` implementation if one exists.
            Some(strategy_fn) => {
                quote_spanned! { strategy_fn.span() =>
                    #member: #strategy_fn(#self_ident, #rhs_ident)?
                }
            }

            // Default behavior is to call the type's `Merge` implementation to handle
            // the merging.
            None => quote_spanned! { member.span() =>
                #member: ::merge_rs::Merge::merge(#self_ident, #rhs_ident)?
            },
        }
    }

    fn gen_variant_arms(MergeVariant { ident, fields }: &MergeVariant) -> proc_macro2::TokenStream {
        let mut self_args_stmt = vec![];
        let mut rhs_args_stmt = vec![];
        let mut impl_stmts = vec![];

        for f in fields {
            let member = &f.member;

            let self_arg_ident = format_ident!("_self_{}", member);
            self_args_stmt.push(quote_spanned! { member.span() =>
                #member: #self_arg_ident
            });

            let rhs_arg_ident = format_ident!("_rhs_{}", member);
            rhs_args_stmt.push(quote_spanned! { member.span() =>
                #member: #rhs_arg_ident
            });

            impl_stmts.push(gen_variant_stmt(&self_arg_ident, &rhs_arg_ident, f));
        }

        quote! {
            (Self::#ident { #(#self_args_stmt),* }, Self::#ident { #(#rhs_args_stmt),* })=> {
                Ok(Self::#ident {
                    #(#impl_stmts),*
                })
            }
        }
    }

    pub(super) fn gen_enum_impl(
        ident: Ident,
        generics: Generics,
        variants: &[MergeVariant],
    ) -> proc_macro2::TokenStream {
        let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
        let arms = variants.iter().map(gen_variant_arms);

        let mut mismatch = None;
        if variants.len() > 1 {
            mismatch = Some(quote! {
                _ => Err(::std::boxed::Box::from("cannot merge different enum variants")),
            });
        }

        quote! {
            #[automatically_derived]
            impl #impl_generics ::merge_rs::Merge for #ident #ty_generics #where_clause {
                fn merge(&self, other: &Self) -> std::result::Result<Self, Box<dyn std::error::Error>> where Self: Sized {
                    match (self, other) {
                        #(#arms),*
                        #mismatch
                    }
                }
            }
        }
    }
}

pub fn do_derive_merge(target: TraitTarget) -> TokenStream {
    match target {
        TraitTarget::Struct {
            ident,
            generics,
            fields,
        } => struct_impl::gen_struct_impl(ident, generics, &fields),
        TraitTarget::Enum {
            ident,
            generics,
            variants,
        } => enum_impl::gen_enum_impl(ident, generics, &variants),
    }
    .into()
}
