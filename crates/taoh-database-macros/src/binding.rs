//! Derives that let `query!` bind an application type as a value.

use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Generics, parse_quote};

pub(crate) fn expand_json(input: DeriveInput) -> TokenStream {
    let name = &input.ident;
    let named = matches!(&input.data, Data::Struct(data) if matches!(data.fields, Fields::Named(_)));
    let (implementation, types, constraints) = input.generics.split_for_impl();
    let predicates: Vec<_> = constraints
        .into_iter()
        .flat_map(|clause| clause.predicates.iter())
        .collect();
    // A type that only serializes, such as one that borrows its fields, still binds. The bound is...
    // higher-ranked so that it isn't a trivially false bound on a type without generics...
    let decode = quote! {
        impl #implementation ::taoh::db::Decode for #name #types
        where
            #(#predicates,)*
            for<'__decode> #name #types: ::taoh::db::__DeserializeOwned,
        {
            fn decode(__laravel_row: &::taoh::db::Row, __laravel_index: usize) -> ::taoh::Result<Self> {
                <::taoh::db::Json<Self> as ::taoh::db::Decode>::decode(__laravel_row, __laravel_index).map(|__laravel_json| __laravel_json.0)
            }
        }
    };
    // An `Encrypted` column of the type encrypts its JSON. The bounds are higher-ranked for the...
    // same reason as `decode`'s...
    let encryptable = quote! {
        impl #implementation ::taoh::crypt::Encryptable for #name #types
        where
            #(#predicates,)*
            for<'__encrypt> #name #types: ::taoh::db::__Serialize
                + ::taoh::db::__DeserializeOwned
                + ::core::clone::Clone
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        {
            fn __encrypt(&self, encrypter: &::taoh::crypt::Encrypter) -> ::taoh::Result<::std::string::String> {
                ::taoh::crypt::__encrypt_json(self, encrypter)
            }

            fn __decrypt(
                payload: &str,
                encrypter: &::taoh::crypt::Encrypter,
            ) -> ::taoh::Result<(Self, bool)> {
                ::taoh::crypt::__decrypt_json(payload, encrypter)
            }

            fn __same(&self, other: &Self) -> bool {
                ::taoh::crypt::__same_json(self, other)
            }
        }
    };
    // A form field of the type validates as the JSON it serializes to. A struct with named fields...
    // validates field by field instead, through `#[taoh::input]` or `Validate`...
    let project = (!named).then(|| {
        quote! {
            impl #implementation ::taoh::validation::__private::Project for #name #types
            where
                #(#predicates,)*
                for<'__project> #name #types: ::taoh::db::__Serialize,
            {
                fn project<'__laravel_a>(
                    &'__laravel_a self,
                    _: ::core::option::Option<&'__laravel_a ::taoh::validation::InputValue>,
                    _: &::taoh::validation::__private::ProjectContext,
                ) -> ::taoh::validation::__private::Decoded<'__laravel_a> {
                    ::taoh::validation::__private::project_json(self)
                }
            }
        }
    });
    let json_column = quote! {
        impl #implementation ::taoh::model::__Json for #name #types #constraints {}
    };
    let binding = binding(name, input.generics, format_ident!("json"), format_ident!("Json"));

    quote!(#binding #decode #encryptable #project #json_column)
}

pub(crate) fn expand_enum(input: DeriveInput) -> syn::Result<TokenStream> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`Enum` requires a fieldless enum",
        ));
    };
    for variant in &data.variants {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "`Enum` requires fieldless variants; use `db::Json` to store an enum with data",
            ));
        }
    }

    let name = input.ident;
    let (implementation, types, constraints) = input.generics.split_for_impl();
    let decode = quote! {
        impl #implementation ::taoh::db::Decode for #name #types #constraints {
            fn decode(__laravel_row: &::taoh::db::Row, __laravel_index: usize) -> ::taoh::Result<Self> {
                ::taoh::db::__decode_enum(__laravel_row, __laravel_index)
            }
        }
    };
    // A form field reads the variant's serde name, so rules see one spelling whichever alias the...
    // request used...
    let project = quote! {
        impl #implementation ::taoh::validation::__private::Project for #name #types #constraints {
            fn project<'__laravel_a>(
                &'__laravel_a self,
                _: ::core::option::Option<&'__laravel_a ::taoh::validation::InputValue>,
                _: &::taoh::validation::__private::ProjectContext,
            ) -> ::taoh::validation::__private::Decoded<'__laravel_a> {
                ::taoh::validation::__private::project_enum(self)
            }
        }

        impl #implementation ::taoh::validation::IntoRuleChoice for #name #types #constraints {
            fn into_rule_choice(self) -> ::std::string::String {
                let ::taoh::validation::__private::Decoded::String(name) =
                    ::taoh::validation::__private::project_enum(&self)
                else {
                    ::core::panic!("{} must serialize to a string to use it in a validation rule", ::core::stringify!(#name));
                };
                name.into_string()
            }
        }

        impl #implementation ::core::convert::From<#name #types> for ::taoh::validation::RuleValue #constraints {
            fn from(variant: #name #types) -> Self {
                Self::from(::taoh::validation::IntoRuleChoice::into_rule_choice(variant))
            }
        }
    };
    let variants = data.variants.iter().map(|variant| &variant.ident);
    let list = quote! {
        impl #implementation ::taoh::Enum for #name #types #constraints {
            const VARIANTS: &'static [Self] = &[#(Self::#variants),*];
        }
    };
    let binding = binding(&name, input.generics, format_ident!("__enum"), format_ident!("Text"));

    Ok(quote! {
        ::taoh::__database! { #binding #decode }
        #project
        #list
    })
}

pub(crate) fn expand_newtype(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "`Newtype` doesn't support generic types",
        ));
    }
    let field = match &input.data {
        Data::Struct(data) if data.fields.len() == 1 => data.fields.iter().next(),
        _ => None,
    };
    let Some(field) = field else {
        return Err(syn::Error::new_spanned(
            name,
            "`Newtype` requires a struct with one field, such as `struct Email(String);`",
        ));
    };
    let inner = &field.ty;
    let (member, construct) = match &field.ident {
        Some(ident) => (
            quote!(#ident),
            quote!(|__laravel_value| Self { #ident: __laravel_value }),
        ),
        None => (quote!(0), quote!(Self)),
    };

    // The bounds that depend on the application's types are higher-ranked, so an impl whose bound...
    // doesn't hold is left out instead of failing to compile on a trivially false bound: a newtype...
    // over a number has no `like`, one over text has no `with_sum`, one without `Add` has no `+=`,...
    // and one without `Display` isn't a key...
    Ok(quote! {
        ::taoh::__database! {
        impl ::taoh::db::Nullable for #name {
            fn null() -> ::taoh::db::Value<'static> {
                <#inner as ::taoh::db::Nullable>::null()
            }
        }
        impl ::core::convert::From<#name> for ::taoh::db::Value<'_> {
            fn from(__laravel_value: #name) -> Self {
                <Self as ::core::convert::From<#inner>>::from(__laravel_value.#member)
            }
        }
        impl<'__laravel> ::core::convert::From<&'__laravel #name> for ::taoh::db::Value<'__laravel> {
            fn from(__laravel_value: &'__laravel #name) -> Self {
                <Self as ::core::convert::From<&'__laravel #inner>>::from(&__laravel_value.#member)
            }
        }
        impl<'__laravel> ::core::convert::From<&&'__laravel #name> for ::taoh::db::Value<'__laravel> {
            fn from(__laravel_value: &&'__laravel #name) -> Self {
                <Self as ::core::convert::From<&'__laravel #name>>::from(*__laravel_value)
            }
        }
        impl ::taoh::db::Decode for #name {
            fn decode(__laravel_row: &::taoh::db::Row, __laravel_index: usize) -> ::taoh::Result<Self> {
                <#inner as ::taoh::db::Decode>::decode(__laravel_row, __laravel_index).map(#construct)
            }
        }
        impl ::taoh::model::__Text for #name where for<'__laravel> #inner: ::taoh::model::__Text {}
        impl ::taoh::model::Numeric for #name where for<'__laravel> #inner: ::taoh::model::Numeric {
            type Sum = <#inner as ::taoh::model::Numeric>::Sum;
        }
        impl ::taoh::model::Ordered for #name
        where
            for<'__laravel> #inner: ::taoh::model::Ordered,
            for<'__laravel> #name: ::taoh::db::__Serialize
                + ::taoh::db::__DeserializeOwned
                + ::core::marker::Send,
        {
            type Value = #name;
        }
        impl ::taoh::model::UpdateValue<#name> for ::taoh::model::Increment<#name>
        where
            for<'__laravel> #name: ::core::ops::Add<Output = #name>
                + ::core::clone::Clone
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        {
            fn __update<__M: ::taoh::model::Model, __U: ::taoh::model::Updates<__M>>(
                self,
                column: ::taoh::model::Column<__M, #name>,
                update: __U,
            ) -> __U {
                update.__increment(column, self.0)
            }
        }
        impl ::taoh::model::UpdateValue<#name> for ::taoh::model::Decrement<#name>
        where
            for<'__laravel> #name: ::core::ops::Sub<Output = #name>
                + ::core::clone::Clone
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        {
            fn __update<__M: ::taoh::model::Model, __U: ::taoh::model::Updates<__M>>(
                self,
                column: ::taoh::model::Column<__M, #name>,
                update: __U,
            ) -> __U {
                update.__decrement(column, self.0)
            }
        }
        impl ::taoh::model::ModelKey for #name
        where
            for<'__laravel> #inner: ::taoh::model::ModelKey,
            for<'__laravel> #name: ::core::clone::Clone
                + ::core::cmp::Eq
                + ::core::hash::Hash
                + ::core::fmt::Debug
                + ::core::fmt::Display
                + ::taoh::db::__Serialize
                + ::taoh::db::__DeserializeOwned
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'static,
        {
            const AGGREGATES: bool = <#inner as ::taoh::model::ModelKey>::AGGREGATES;

            fn source() -> ::taoh::model::KeySource<Self> {
                match <#inner as ::taoh::model::ModelKey>::source() {
                    ::taoh::model::KeySource::Database => ::taoh::model::KeySource::Database,
                    ::taoh::model::KeySource::Generated(__laravel_key) => {
                        ::taoh::model::KeySource::Generated((#construct)(__laravel_key))
                    }
                    ::taoh::model::KeySource::Input => ::taoh::model::KeySource::Input,
                }
            }
        }
        }
        impl ::taoh::validation::__private::Project for #name
        where
            for<'__laravel> #inner: ::taoh::validation::__private::Project,
        {
            const HAS_TRANSFORM: bool = <#inner as ::taoh::validation::__private::Project>::HAS_TRANSFORM;

            fn project<'__laravel_a>(
                &'__laravel_a self,
                raw: ::core::option::Option<&'__laravel_a ::taoh::validation::InputValue>,
                ctx: &::taoh::validation::__private::ProjectContext,
            ) -> ::taoh::validation::__private::Decoded<'__laravel_a> {
                ::taoh::validation::__private::Project::project(&self.#member, raw, ctx)
            }

            fn transform(&mut self) {
                ::taoh::validation::__private::Project::transform(&mut self.#member);
            }
        }
        impl ::taoh::validation::__private::TransformText for #name
        where
            for<'__laravel> #inner: ::taoh::validation::__private::TransformText,
        {
            fn transform_text(&mut self, transform: ::taoh::validation::__private::TextTransform) {
                ::taoh::validation::__private::TransformText::transform_text(&mut self.#member, transform);
            }
        }
        impl ::taoh::url::RouteParam for #name where for<'__laravel> #inner: ::taoh::url::RouteParam {
            fn to_route_param(&self) -> ::std::string::String {
                ::taoh::url::RouteParam::to_route_param(&self.#member)
            }
        }
    })
}

/// The impls `query!` needs to bind the type by value or through references, encoding it with the
/// `Value` constructor `encode`, and to bind `None` as the SQL NULL of the `Value` variant `null`.
fn binding(name: &Ident, mut generics: Generics, encode: Ident, null: Ident) -> TokenStream {
    let types = {
        let (_, types, _) = generics.split_for_impl();
        quote! { #types }
    };
    generics.make_where_clause().predicates.push(parse_quote! {
        #name #types: ::taoh::db::__Serialize
    });
    let (implementation, _, constraints) = generics.split_for_impl();

    quote! {
        impl #implementation ::taoh::db::JsonElement for #name #types #constraints {}
        impl #implementation ::taoh::db::Nullable for #name #types #constraints {
            fn null() -> ::taoh::db::Value<'static> {
                ::taoh::db::Value::#null(None)
            }
        }
        impl #implementation ::core::convert::From<#name #types>
            for ::taoh::db::Value<'_> #constraints
        {
            fn from(__laravel_value: #name #types) -> Self { Self::#encode(__laravel_value) }
        }
        impl #implementation ::core::convert::From<&#name #types>
            for ::taoh::db::Value<'_> #constraints
        {
            fn from(__laravel_value: &#name #types) -> Self { Self::#encode(__laravel_value) }
        }
        impl #implementation ::core::convert::From<&&#name #types>
            for ::taoh::db::Value<'_> #constraints
        {
            fn from(__laravel_value: &&#name #types) -> Self { Self::#encode(*__laravel_value) }
        }
    }
}
