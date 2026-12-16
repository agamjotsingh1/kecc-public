use std::fmt::format;
use std::io::{Result, Write};

use lang_c::ast::*;
use lang_c::span::Node;

use crate::write_base::*;

impl<T: WriteLine> WriteLine for Node<T> {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        self.node.write_line(indent, write)
    }
}

impl WriteLine for Declaration {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        writeln!(write, "hekki")?;
        Ok(())
    }
}

impl<T: WriteString> WriteString for Node<T> {
    fn write_string(&self) -> String {
        self.node.write_string()
    }
}

impl WriteLine for TranslationUnit {
    /// VERY BIG HINT: You should start by understanding the [`writeln!`](https://doc.rust-lang.org/std/macro.writeln.html) macro.
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        todo!()
    }
}

impl WriteString for Initializer {
    fn write_string(&self) -> String {
        todo!()
    }
}

impl WriteString for StorageClassSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::Typedef => "typedef".to_string(),
            Self::Extern => "extern".to_string(),
            Self::Static => "static".to_string(),
            Self::ThreadLocal => "_Thread_local".to_string(),
            Self::Auto => "auto".to_string(),
            Self::Register => "register".to_string(),
        }
    }
}

impl WriteString for TypeSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::Void => "void".to_string(),
            Self::Char => "char".to_string(),
            Self::Short => "short".to_string(),
            Self::Int => "int".to_string(),
            Self::Long => "long".to_string(),
            Self::Float => "float".to_string(),
            Self::Double => "double".to_string(),
            Self::Signed => "signed".to_string(),
            Self::Unsigned => "unsigned".to_string(),
            Self::Bool => "_Bool".to_string(),
            Self::Complex => "_Complex".to_string(),
            Self::TypedefName(id) => id.node.name.clone(),
            Self::Atomic(typename) => format!("_Atomic({})", typename.write_string()),
            Self::Struct(structname) => structname.write_string(),
            Self::Enum(_) => unimplemented!("TypeSpecifier::Enum"),
            Self::TypeOf(_) => unimplemented!("typeof"),
            Self::TS18661Float(_) => unimplemented!("_FloatN"),
        }
    }
}

impl WriteString for TypeQualifier {
    fn write_string(&self) -> String {
        match self {
            Self::Const => "const".to_string(),
            Self::Restrict => "restrict".to_string(),
            Self::Volatile => "volatile".to_string(),
            Self::Atomic => "_Atomic".to_string(),
            Self::Nonnull => "_Nonnull".to_string(),
            Self::NullUnspecified => "_Null_unspecified".to_string(),
            Self::Nullable => "_Nullable".to_string(),
        }
    }
}

impl WriteString for SpecifierQualifier {
    fn write_string(&self) -> String {
        match self {
            Self::TypeSpecifier(specifier) => specifier.write_string(),
            Self::TypeQualifier(qualifier) => qualifier.write_string(),
            Self::Extension(_) => unimplemented!("GNU extensions"),
        }
    }
}

impl WriteString for TypeName {
    fn write_string(&self) -> String {
        let specifiers = self
            .specifiers
            .iter()
            .map(|s| s.write_string())
            .collect::<Vec<_>>()
            .join(" ");

        match &self.declarator {
            Some(declarator) => format!("{} {}", specifiers, declarator.write_string()),
            None => specifiers,
        }
    }
}

impl WriteString for StructKind {
    fn write_string(&self) -> String {
        match self {
            Self::Struct => "struct".to_string(),
            Self::Union => "union".to_string(),
        }
    }
}

impl WriteString for Identifier {
    fn write_string(&self) -> String {
        self.name.clone()
    }
}

impl WriteString for StructType {
    fn write_string(&self) -> String {
        // by default includes the struct kind (always)
        let mut disp = self.kind.write_string();

        if let Some(ident) = &self.identifier {
            disp.push_str(&format!(" {}", ident.write_string()));
        }

        if let Some(decs) = &self.declarations {
            disp.push_str(" { ");
            disp.push_str(&decs
                .iter()
                .map(|d| d.write_string())
                .map(|s| format!("{}; ", s))
                .collect::<Vec<_>>()
                .join(" ")
            );
            disp.push_str(" }");
        }

        disp
    }
}

impl WriteString for StructDeclarator {
    fn write_string(&self) -> String {
        if let Some(_) = self.bit_width {
            unimplemented!("Bit width");
        }

        match &self.declarator {
            Some(dec) => dec.write_string(),
            None => String::new(),
        }
    }
}

impl WriteString for StructField {
    fn write_string(&self) -> String {
        let specs = self
            .specifiers
            .iter()
            .map(|s| s.write_string())
            .collect::<Vec<_>>()
            .join(" ");

        let decs = self
            .declarators
            .iter()
            .map(|d| d.write_string())
            .collect::<Vec<_>>()
            .join(", ");

        String::from(format!("{} {}", specs, decs))
    }
}

impl WriteString for StructDeclaration {
    fn write_string(&self) -> String {
        match self {
            Self::Field(field) => field.write_string(),
            Self::StaticAssert(_) => unimplemented!("StaticAssert"),
        }
    }
}

impl WriteString for DeclarationSpecifier {
    fn write_string(&self) -> String {
        match self {
            Self::StorageClass(node) => node.write_string(),
            Self::TypeSpecifier(node) => node.write_string(),
            Self::TypeQualifier(node)  => node.write_string(),
            _ => unimplemented!("DeclarationSpecifier::Function, Alignment, Extension")
        }
    }
}

impl WriteString for DeclaratorKind {
    fn write_string(&self) -> String {
        match self {
            Self::Abstract => String::new(),
            Self::Identifier(ident) => ident.write_string(),
            Self::Declarator(dec) => format!("({})", dec.write_string()),
        }
    }
}

impl WriteString for PointerQualifier {
    fn write_string(&self) -> String {
        match self {
            Self::TypeQualifier(typequal) => typequal.write_string(),
            Self::Extension(_) => unimplemented!("PointerQualifer::Extension"),
        }
    }
}

impl WriteString for ArraySize {
    fn write_string(&self) -> String {
        match self {
            Self::Unknown => "[]".to_string(),
            Self::VariableUnknown => "[*]".to_string(),
            Self::VariableExpression(expr)=> format!("[{}]", expr.write_string()),
            Self::StaticExpression(expr)=> format!("[static {}]", expr.write_string()),
        }
    }
}

impl WriteString for ArrayDeclarator {
    fn write_string(&self) -> String {
        if self.qualifiers.len() > 0 {
            unimplemented!("ArrayDeclarator::qualifier")
        }

        self.size.write_string()
    }
}

impl WriteString for ParameterDeclaration {
    fn write_string(&self) -> String {
        if self.extensions.len() > 0 {
            unimplemented!("ParameterDeclaration::extensions")
        }

        let specs = self
            .specifiers
            .iter()
            .map(|s| s.write_string())
            .collect::<Vec<_>>()
            .join(" ");

        match &self.declarator {
            Some(dec) => format!("{} {}", specs, dec.write_string()),
            None => specs,
        }
    }
}

impl WriteString for FunctionDeclarator {
    fn write_string(&self) -> String {
        if Ellipsis::Some == self.ellipsis {
            unimplemented!("FunctionDeclarator::Ellipsis")
        }

        format!("({})",
            self.parameters
                .iter()
                .map(|p| p.write_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

impl WriteString for DerivedDeclarator {
    fn write_string(&self) -> String {
        match self {
            Self::Pointer(ptrqual) => {
                format!("* {}", ptrqual.iter()
                        .map(|p| p.write_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            },
            Self::Array(arrdec) => arrdec.write_string(),
            Self::Function(funcdec) => funcdec.write_string(),
            Self::KRFunction(idents) => {
                format!("({})", idents.iter()
                        .map(|ident| ident.write_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            },
            Self::Block(_) => unimplemented!("DerivedDeclarator::Block")
        }
    }
}

impl WriteString for Declarator {
    fn write_string(&self) -> String {
        let mut ptrs = String::new();
        let mut others = String::new();

        let kind = self.kind.write_string();

        for der in self.derived.iter() {
            match der.node {
                DerivedDeclarator::Pointer(_) => {
                    ptrs.push_str(&der.write_string());
                },
                _ => {
                    others.push_str(&der.write_string());
                }
            }
        };

        format!("{} {} {}", ptrs, kind, others)
    }
}

