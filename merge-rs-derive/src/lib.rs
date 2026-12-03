use proc_macro::TokenStream;
use syn::{Data, DeriveInput, Field, LitBool, Member, Path, Token};

struct MergeField {
    member: Member,
    strategy: Option<Path>,
    skip: bool,
}

impl MergeField {
    fn new(member: &Member, field: &Field) -> syn::Result<Self> {
        let mut strategy = None;
        let mut skip = None;
        for attr in &field.attrs {
            if !attr.path().is_ident("merge_field") {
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
                } else if meta.path.is_ident("strategy") {
                    if strategy.is_some() {
                        return Err(meta.error("duplicate `strategy` option"));
                    }
                    strategy = Some(meta.value()?.parse::<Path>()?);
                } else {
                    return Err(
                        meta.error("unknown `merge_field` option, expected `skip` or `strategy`")
                    );
                }

                if skip.is_some_and(|val| val) && strategy.is_some() {
                    return Err(meta.error("cannot use both `skip` and `strategy`"));
                }

                Ok(())
            })?;
        }
        Ok(Self {
            member: member.clone(),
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
    let members = data.fields.members();
    for (field, member) in data.fields.iter().zip(members) {
        match MergeField::new(&member, field) {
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

mod merge;
mod merge_mut;

#[proc_macro_derive(MergeMut, attributes(merge_field))]
pub fn derive_merge_mut(input: TokenStream) -> TokenStream {
    merge_mut::do_derive_merge_mut(input)
}

#[proc_macro_derive(Merge, attributes(merge_field))]
pub fn derive_merge(input: TokenStream) -> TokenStream {
    merge::do_derive_merge(input)
}
