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

    pub(super) fn gen_struct_impl(
        ident: Ident,
        generics: Generics,
        fields: &[MergeField],
    ) -> proc_macro2::TokenStream {
        let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
        let fields = gen_field_stmts(fields);
        quote! {
            #[automatically_derived]
            impl #impl_generics ::merge_rs::MergeMut for #ident #ty_generics #where_clause {
                fn merge_mut(&mut self, other: &Self) -> std::result::Result<(), Box<dyn std::error::Error>> {
                    #(#fields)*
                    Ok(())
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
    ) -> Option<proc_macro2::TokenStream> {
        match strategy {
            // Regardless of the strategy, if the field is flagged as skip then
            // do not add a `.merge_mut()` call.
            _ if *skip => None,

            // Next, use the strategy function if one is defined and allow it to
            // override the type's `MergeMut` implementation if one exists.
            Some(strategy_fn) => Some(quote_spanned! { strategy_fn.span() =>
                let () = #strategy_fn(#self_ident, #rhs_ident)?;
            }),

            // Default behavior is to call the type's `MergeMut` implementation to
            // handle the merging.
            None => Some(quote_spanned! { member.span() =>
                ::merge_rs::MergeMut::merge_mut(#self_ident, #rhs_ident)?;
            }),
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

            if let Some(stmt) = gen_variant_stmt(&self_arg_ident, &rhs_arg_ident, f) {
                impl_stmts.push(stmt);
            }
        }

        quote! {
            (Self::#ident { #(#self_args_stmt),* }, Self::#ident { #(#rhs_args_stmt),* })=> {
                #(#impl_stmts)*
                Ok(())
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
            impl #impl_generics ::merge_rs::MergeMut for #ident #ty_generics #where_clause {
                fn merge_mut(&mut self, other: &Self) -> std::result::Result<(), Box<dyn std::error::Error>> where Self: Sized {
                    match (self, other) {
                        #(#arms),*
                        #mismatch
                    }
                }
            }
        }
    }
}

pub fn do_derive_merge_mut(target: TraitTarget) -> TokenStream {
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
