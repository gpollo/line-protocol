use quote::{ToTokens, quote};
use syn::Ident;

pub enum GeneratorVariantKind {
    Named,
    Unnamed,
    Unit,
}

impl ToTokens for GeneratorVariantKind {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(match self {
            GeneratorVariantKind::Named => quote!({ .. }),
            GeneratorVariantKind::Unnamed => quote!((..)),
            GeneratorVariantKind::Unit => quote!(),
        });
    }
}

pub struct GeneratorVariant<'a> {
    pub kind: GeneratorVariantKind,
    pub target: &'a Ident,
    pub variant: &'a Ident,
    pub value: String,
}

impl<'a> ToTokens for GeneratorVariant<'a> {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let kind = &self.kind;
        let target = &self.target;
        let variant = &self.variant;
        let value = &self.value;

        tokens.extend(quote!(
            #target::#variant #kind => #value
        ));
    }
}

pub struct GeneratorImpl<'a> {
    pub target: &'a Ident,
    pub variants: Vec<GeneratorVariant<'a>>,
}

impl<'a> ToTokens for GeneratorImpl<'a> {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        let target = &self.target;
        let variants = &self.variants;

        tokens.extend(quote!(
            impl LineProtocolTag for #target {
                fn write_key_value_with_comma(&self, buffer: &mut String, key: &str) {
                    use std::fmt::Write;

                    let value = match self {
                        #(#variants),*
                    };

                    write!(buffer, ",{}={}", key, value).unwrap();
                }
            }
        ));
    }
}

impl<'a> GeneratorImpl<'a> {
    pub fn tokenstream(&self) -> proc_macro2::TokenStream {
        quote!(#self)
    }
}
