//! Procedural macro implementation for
//! [`to_values::ToInputVector`](https://docs.rs/to-values/latest/to_values/trait.ToInputVector.html).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use proc_macro::TokenStream;

use proc_macro_crate::{FoundCrate, crate_name};
use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Error, Field, Fields, Ident, Result, Type, parse_macro_input, parse_quote,
};

/// Derives
/// [`to_values::ToInputVector`](https://docs.rs/to-values/latest/to_values/trait.ToInputVector.html)
/// for a struct.
///
/// Fields are flattened in declaration order. Mark a field with `#[input(skip)]`
/// to leave it out of both the output vector and its capacity calculation.
#[proc_macro_derive(ToInputVector, attributes(input))]
pub fn derive_to_input_vector(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match expand(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand(input: DeriveInput) -> Result<proc_macro2::TokenStream> {
    let crate_path = to_values_path(&input.ident);
    let ident = input.ident;
    let fields = match input.data {
        Data::Struct(data) => data.fields,
        Data::Enum(_) | Data::Union(_) => {
            return Err(Error::new_spanned(
                ident,
                "ToInputVector can only be derived for structs",
            ));
        }
    };

    let fields = included_fields(fields)?;
    let mut generics = input.generics;
    let where_clause = generics.make_where_clause();
    for (_, field_type) in &fields {
        where_clause
            .predicates
            .push(parse_quote!(#field_type: #crate_path::ToInputVector));
    }

    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let lengths = fields.iter().map(|(member, _)| {
        quote!(
            length = length.saturating_add(
                #crate_path::ToInputVector::input_vector_len(&self.#member)
            );
        )
    });
    let appends = fields.iter().map(|(member, _)| {
        quote!(#crate_path::ToInputVector::append_input_vector(&self.#member, output);)
    });

    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #crate_path::ToInputVector for #ident #type_generics #where_clause {
            #[inline]
            fn input_vector_len(&self) -> usize {
                let mut length = 0usize;
                #(#lengths)*
                length
            }

            #[inline]
            fn append_input_vector(&self, output: &mut #crate_path::__InputVector) {
                #(#appends)*
            }
        }
    })
}

fn to_values_path(derive_target: &Ident) -> proc_macro2::TokenStream {
    match crate_name("to-values") {
        // This macro lives in a companion crate, so even doctests for
        // `to-values` must refer to it through an external-crate path.
        Ok(FoundCrate::Itself) => quote!(::to_values),
        Ok(FoundCrate::Name(name)) => {
            let crate_ident = format_ident!("{}", name, span = derive_target.span());
            quote!(::#crate_ident)
        }
        Err(_) => quote!(::to_values),
    }
}

fn included_fields(fields: Fields) -> Result<Vec<(proc_macro2::TokenStream, Type)>> {
    fields
        .iter()
        .enumerate()
        .filter_map(|(index, field)| match field_is_skipped(field) {
            Ok(true) => None,
            Ok(false) => Some(Ok((field_member(field, index), field.ty.clone()))),
            Err(error) => Some(Err(error)),
        })
        .collect()
}

fn field_member(field: &Field, index: usize) -> proc_macro2::TokenStream {
    match &field.ident {
        Some(ident) => quote!(#ident),
        None => {
            let index = syn::Index::from(index);
            quote!(#index)
        }
    }
}

fn field_is_skipped(field: &Field) -> Result<bool> {
    let mut skipped = false;

    for attribute in &field.attrs {
        if !attribute.path().is_ident("input") {
            continue;
        }

        let mut has_argument = false;
        attribute.parse_nested_meta(|meta| {
            has_argument = true;
            if meta.path.is_ident("skip") && meta.input.is_empty() {
                skipped = true;
                Ok(())
            } else {
                Err(meta.error("expected `#[input(skip)]`"))
            }
        })?;

        if !has_argument {
            return Err(Error::new_spanned(attribute, "expected `#[input(skip)]`"));
        }
    }

    Ok(skipped)
}
