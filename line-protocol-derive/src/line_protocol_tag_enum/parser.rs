use convert_case::{Case, Casing};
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
                    let value = meta.value()?;
                    let literal = value.parse::<LitStr>()?;
                    settings.set_rename(literal.value())?;
                } else {
                    Err(settings.error(&format!("unknown attribute '{}'", meta.path.require_ident()?)))?;
                }

                Ok(())
            })?;
        }

        Ok(settings)
    }

    fn set_rename(&mut self, value: String) -> Result<(), Error> {
        let message = match self.rename.replace(value) {
            None => return Ok(()),
            Some(_) => "#[line_protocol(rename = \"...\")] can only be used once per field",
        };

        Err(self.error(message))
    }

    fn error(&self, message: &str) -> Error {
        Error::new(self.variant.ident.span(), message)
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
                    let value = meta.value()?;
                    let literal = value.parse::<LitStr>()?;
                    settings.set_case(literal.value())?;
                } else {
                    Err(settings.error(&format!("unknown attribute '{}'", meta.path.require_ident()?)))?;
                }

                Ok(())
            })?;
        }

        Ok(settings)
    }

    fn set_case(&mut self, value: String) -> Result<(), Error> {
        let case = match value.as_str() {
            "kebab" => EnumCase::Kebab,
            "snake" => EnumCase::Snake,
            "pascal" => EnumCase::Pascal,
            s => {
                return Err(self.error(&format!("#[line_protocol(case = \"{}\")] isn't a valid case type", s)));
            }
        };

        let message = match self.case.replace(case) {
            None => return Ok(()),
            Some(_) => "#[line_protocol(case = \"...\")] can only be used once",
        };

        Err(self.error(message))
    }

    fn error(&self, message: &str) -> Error {
        Error::new(self.target.span(), message)
    }

    pub fn generator(&'a self) -> GeneratorImpl<'a> {
        let case = self.case.clone().unwrap_or(EnumCase::Kebab);

        GeneratorImpl {
            target: self.target,
            variants: self.variants.iter().map(|v| v.generator(&case)).collect(),
        }
    }
}
