use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Fields, ItemEnum, Type};

/// `#[morph]` on an enum whose variants each hold one model, such as `Post(Post)`.
pub(crate) fn expand(item: ItemEnum) -> syn::Result<TokenStream> {
    crate::without_generics(&item.generics, "`#[morph]` requires an enum")?;
    let mut variants = Vec::new();
    for variant in &item.variants {
        let model = match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => &fields.unnamed[0].ty,
            _ => {
                return Err(syn::Error::new_spanned(
                    variant,
                    format!(
                        "each variant of a `#[morph]` enum holds one model, as in `{0}({0})`",
                        variant.ident
                    ),
                ));
            }
        };
        variants.push((&variant.ident, model));
    }
    let Some((_, first)) = variants.first() else {
        return Err(syn::Error::new_spanned(
            &item.ident,
            "a `#[morph]` enum lists the models its relations may hold, as in `Post(Post)`",
        ));
    };

    let name = &item.ident;
    let vis = &item.vis;
    let find_doc = format!(
        "The model that a morph name and a key name, such as a form's type and key fields, as a `{name}`, or \
         `None` when no row has the key."
    );
    let model = quote!(::taoh::model::Model);
    let entries = variants.iter().map(|(variant, ty)| {
        let others = variants
            .iter()
            .filter(|(other, _)| other != variant)
            .map(|(other, _)| quote!(Self::#other(_) => ::core::option::Option::None,));
        quote_spanned! {ty.span()=>
            &::taoh::model::__Variant::<Self, #ty>::new(Self::#variant, |__laravel_value| match __laravel_value {
                Self::#variant(__laravel_model) => ::core::option::Option::Some(__laravel_model),
                #(#others)*
            })
        }
    });
    let morphs = variants.iter().map(
        |(variant, ty)| quote_spanned!(ty.span()=> Self::#variant(_) => ::taoh::model::MorphType::of::<#ty>(),),
    );
    let keys = variants.iter().map(|(variant, ty)| {
        quote_spanned!(ty.span()=> Self::#variant(__laravel_model) => ::taoh::model::__key::<#ty>(__laravel_model),)
    });
    let names = variants
        .iter()
        .map(|(_, ty)| quote_spanned!(ty.span()=> <#ty as #model>::META.morph));
    let impls = variants.iter().map(|(variant, ty): &(_, &Type)| {
        quote_spanned! {ty.span()=>
            impl ::taoh::model::Variant<#ty> for #name {}

            impl ::core::convert::From<#ty> for #name {
                fn from(__laravel_model: #ty) -> Self {
                    Self::#variant(__laravel_model)
                }
            }
        }
    });

    Ok(quote! {
        #[derive(::core::clone::Clone, ::core::fmt::Debug, ::taoh::model::__serde::Serialize)]
        #[serde(crate = "::taoh::model::__serde", untagged)]
        #item

        impl ::taoh::model::Morph for #name {
            type Key = <#first as #model>::Key;

            const __VARIANTS: &'static [&'static dyn ::taoh::model::__MorphVariant<Self>] = &[#(#entries),*];

            fn morph(&self) -> ::taoh::model::MorphType<Self> {
                match self {
                    #(#morphs)*
                }
            }

            fn key(&self) -> &Self::Key {
                match self {
                    #(#keys)*
                }
            }
        }

        impl #name {
            #[doc = #find_doc]
            ///
            /// # Errors
            /// Fails when the connection can't be resolved, or on query or mapping errors.
            #[track_caller]
            #vis fn find(
                morph: ::taoh::model::MorphType<Self>,
                key: <Self as ::taoh::model::Morph>::Key,
            ) -> impl ::core::future::Future<Output = ::taoh::Result<::core::option::Option<Self>>> + ::core::marker::Send {
                ::taoh::model::__find(morph, key)
            }
        }

        impl ::taoh::model::IntoMorph<#name> for &#name {
            fn __morph(self) -> #name {
                ::core::clone::Clone::clone(self)
            }
        }

        impl ::taoh::model::IntoMorphParent<#name> for &#name {
            fn __morph_parent(self) -> ::taoh::model::MorphParent<#name> {
                ::taoh::model::MorphParent::Model(::core::clone::Clone::clone(self))
            }
        }

        const _: () = ::taoh::model::__distinct_morphs(&[#(#names),*]);

        #(#impls)*
    })
}
