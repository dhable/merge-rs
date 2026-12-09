use proc_macro::TokenStream;
use syn::{
    parse_macro_input, Data, DeriveInput, Field, Fields, Generics, Ident, LitBool, Member, Path,
    Token,
};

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

    fn parse(fields: &Fields) -> syn::Result<Vec<MergeField>> {
        let mut res = vec![];
        let mut errors: Option<syn::Error> = None;

        let members = fields.members();
        for (field, member) in fields.iter().zip(members) {
            match MergeField::new(&member, field) {
                Ok(field) => res.push(field),
                Err(e) => match &mut errors {
                    Some(errors) => errors.combine(e),
                    None => errors = Some(e),
                },
            }
        }

        match errors {
            Some(e) => Err(e),
            None => Ok(res),
        }
    }
}

struct MergeTarget {
    ident: Ident,
    generics: Generics,
    fields: Vec<MergeField>,
}

impl MergeTarget {
    fn new(ident: Ident, generics: Generics, fields: Vec<MergeField>) -> Self {
        Self {
            ident,
            generics,
            fields,
        }
    }
}

// struct EnumTarget {...} to hold enum data

enum TraitTarget {
    Struct(MergeTarget),
}

impl TraitTarget {
    fn parse(parsed: DeriveInput) -> syn::Result<Self> {
        match &parsed.data {
            Data::Struct(data) => {
                let fields = MergeField::parse(&data.fields)?;
                let target = MergeTarget::new(parsed.ident, parsed.generics, fields);
                Ok(Self::Struct(target))
            }
            Data::Enum(_) | Data::Union(_) => Err(syn::Error::new_spanned(
                &parsed.ident,
                "`Merge` and `MergeMut` can only be derived for structs",
            )),
        }
    }
}

mod merge;
mod merge_mut;

#[proc_macro_derive(MergeMut, attributes(merge_field))]
pub fn derive_merge_mut(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as DeriveInput);
    let parsed = match TraitTarget::parse(parsed) {
        Err(e) => return e.to_compile_error().into(),
        Ok(data) => data,
    };
    merge_mut::do_derive_merge_mut(parsed)
}

#[proc_macro_derive(Merge, attributes(merge_field))]
pub fn derive_merge(input: TokenStream) -> TokenStream {
    let parsed = parse_macro_input!(input as DeriveInput);
    let parsed = match TraitTarget::parse(parsed) {
        Err(e) => return e.to_compile_error().into(),
        Ok(data) => data,
    };
    merge::do_derive_merge(parsed)
}
