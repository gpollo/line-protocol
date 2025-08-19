use convert_case::{Case, Casing};
use syn::meta::ParseNestedMeta;
use syn::{Attribute, DataEnum, Error, Fields, Ident, LitStr, Variant};

use crate::line_protocol_tag_enum::generator::{GeneratorImpl, GeneratorVariant, GeneratorVariantKind};

#[derive(Clone)]
pub enum EnumCase {
    Kebab,
    Pascal,
    Snake,
}

impl EnumCase {
    fn convert(&self, ident: &Ident) -> String {
        let original = ident.to_string();

        match self {
            EnumCase::Kebab => original.to_case(Case::Kebab),
            EnumCase::Pascal => original.to_case(Case::Pascal),
            EnumCase::Snake => original.to_case(Case::Snake),
        }
    }
}

pub struct EnumVariantSettings<'a> {
    pub target: &'a Ident,
    pub variant: &'a Variant,
    pub rename: Option<String>,
}

impl<'a> EnumVariantSettings<'a> {
    fn new(target: &'a Ident, variant: &'a Variant) -> Result<Self, Error> {
        let mut settings = Self {
            target,
            variant,
            rename: None,
        };

        for attr in &variant.attrs {
            attr.parse_nested_meta(|meta| {
                if meta.path.require_ident()? == "rename" {
                    settings.set_rename(&meta)?;
                } else {
                    return Err(meta.error(format!("unknown attribute '{}'", meta.path.require_ident()?)));
                }

                Ok(())
            })?;
        }

        Ok(settings)
    }

    fn set_rename(&mut self, meta: &ParseNestedMeta) -> Result<(), Error> {
        let litteral = meta.value()?.parse::<LitStr>()?.value();

        match self.rename.replace(litteral) {
            None => Ok(()),
            Some(_) => Err(meta.error("#[line_protocol(rename = \"...\")] can only be used once per field")),
        }
    }

    fn generator(&'a self, case: &EnumCase) -> GeneratorVariant<'a> {
        let kind = match self.variant.fields {
            Fields::Named(_) => GeneratorVariantKind::Named,
            Fields::Unnamed(_) => GeneratorVariantKind::Unnamed,
            Fields::Unit => GeneratorVariantKind::Unit,
        };

        let value = match &self.rename {
            Some(rename) => rename.clone(),
            None => case.convert(&self.variant.ident),
        };

        GeneratorVariant {
            kind,
            target: self.target,
            variant: &self.variant.ident,
            value,
        }
    }
}

pub struct EnumSettings<'a> {
    pub target: &'a Ident,
    pub variants: Vec<EnumVariantSettings<'a>>,
    pub case: Option<EnumCase>,
}

impl<'a> EnumSettings<'a> {
    pub fn new(target: &'a Ident, data: &'a DataEnum, attrs: &[Attribute]) -> Result<Self, Error> {
        let mut settings = Self {
            target,
            variants: data
                .variants
                .iter()
                .map(|v| EnumVariantSettings::new(target, v))
                .collect::<Result<Vec<_>, _>>()?,
            case: None,
        };

        for attr in attrs {
            attr.parse_nested_meta(|meta| {
                if meta.path.require_ident()? == "case" {
                    settings.set_case(&meta)?;
                } else {
                    return Err(meta.error(format!("unknown attribute '{}'", meta.path.require_ident()?)));
                }

                Ok(())
            })?;
        }

        Ok(settings)
    }

    fn set_case(&mut self, meta: &ParseNestedMeta) -> Result<(), Error> {
        let value = meta.value()?;
        let value_span = value.span();
        let literal = value.parse::<LitStr>()?.value();

        let case = match literal.as_str() {
            "kebab" => EnumCase::Kebab,
            "snake" => EnumCase::Snake,
            "pascal" => EnumCase::Pascal,
            _ => {
                return Err(Error::new(
                    value_span,
                    "#[line_protocol(case = \"...\")] received invalid case type",
                ));
            }
        };

        match self.case.replace(case) {
            None => Ok(()),
            Some(_) => Err(meta.error("#[line_protocol(case = \"...\")] can only be used once")),
        }
    }

    pub fn generator(&'a self) -> GeneratorImpl<'a> {
        let case = self.case.clone().unwrap_or(EnumCase::Kebab);

        GeneratorImpl {
            target: self.target,
            variants: self.variants.iter().map(|v| v.generator(&case)).collect(),
        }
    }
}
