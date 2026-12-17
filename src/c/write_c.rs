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

impl<T: WriteString> WriteString for Node<T> {
    fn write_string(&self) -> String {
        self.node.write_string()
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

impl WriteString for IntegerBase {
    fn write_string(&self) -> String {
        match self {
            Self::Decimal => "".to_string(),
            Self::Octal => "0".to_string(),
            Self::Hexadecimal => "0x".to_string(),
            Self::Binary => "0b".to_string(),
        }
    }
}

impl WriteString for IntegerSize {
    fn write_string(&self) -> String {
        match self {
            Self::Int => "".to_string(),
            Self::Long => "l".to_string(),
            Self::LongLong => "ll".to_string(),
        }
    }
}

impl WriteString for IntegerSuffix {
    fn write_string(&self) -> String {
        if self.imaginary {
            unimplemented!("IntegerSuffix::imaginary")
        }

        format!("{}{}", if self.unsigned { "u" } else { "" }, self.size.write_string())
    }
}

impl WriteString for Integer {
    fn write_string(&self) -> String {
        format!("{}{}{}", self.base.write_string(), self.number, self.suffix.write_string())
    }
}

impl WriteString for FloatBase {
    fn write_string(&self) -> String {
        match self {
            Self::Decimal => "".to_string(),
            Self::Hexadecimal => "0x".to_string(),
        }
    }
}

impl WriteString for FloatFormat {
    fn write_string(&self) -> String {
        match self {
            Self::Float => "f".to_string(),
            Self::Double => "".to_string(),
            Self::LongDouble => "l".to_string(),
            Self::TS18661Format(_) => unimplemented!("FloatFormat::TS18661Format"),
        }
    }
}

impl WriteString for FloatSuffix {
    fn write_string(&self) -> String {
        if self.imaginary {
            unimplemented!("FloatSuffix::imaginary")
        }

        self.format.write_string()
    }
}

impl WriteString for Float {
    fn write_string(&self) -> String {
        format!("{}{}{}", self.base.write_string(), self.number, self.suffix.write_string())
    }
}

impl WriteString for Constant {
    fn write_string(&self) -> String {
        match self {
            Self::Integer(integer) => integer.write_string(),
            Self::Float(float) => float.write_string(),
            Self::Character(string) => string.clone(),
        }
    }
}

impl WriteString for MemberOperator {
    fn write_string(&self) -> String {
        match self {
            Self::Direct => ".".to_string(),
            Self::Indirect => "->".to_string(),
        }
    }
}

impl WriteString for MemberExpression {
    fn write_string(&self) -> String {
        format!("{}{}{}", self.expression.write_string(),
            self.operator.write_string(),
            self.identifier.write_string()
        )
    }
}

impl WriteString for CallExpression {
    fn write_string(&self) -> String {
        let args = self.arguments
            .iter()
            .map(|a| a.write_string())
            .collect::<Vec<_>>()
            .join(", ");

        format!("{}({})", self.callee.write_string(), args)
    }
}

impl WriteString for SizeOfTy {
    fn write_string(&self) -> String {
        format!("sizeof({})", self.0.write_string())
    }
}

impl WriteString for SizeOfVal {
    fn write_string(&self) -> String {
        format!("sizeof({})", self.0.write_string())
    }
}

impl WriteString for AlignOf {
    fn write_string(&self) -> String {
        format!("_Alignof({})", self.0.write_string())
    }
}

impl WriteString for UnaryOperator {
    fn write_string(&self) -> String {
        match self {
            Self::PostIncrement | Self::PreIncrement => "++",
            Self::PostDecrement | Self::PreDecrement => "--",
            Self::Address => "&",
            Self::Indirection => "*",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Complement => "~",
            Self::Negate => "!",
        }
        .to_string()
    }
}

impl WriteString for UnaryOperatorExpression {
    fn write_string(&self) -> String {
        let operator = self.operator.write_string();
        let operand = self.operand.write_string();

        match self.operator.node {
            UnaryOperator::PostIncrement | UnaryOperator::PostDecrement => {
                format!("({}){}", operand, operator)
            }
            _ => format!("{}({})", operator, operand),
        }
    }
}

impl WriteString for BinaryOperator {
    fn write_string(&self) -> String {
        match self {
            Self::Index => "[]",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::Modulo => "%",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::ShiftLeft => "<<",
            Self::ShiftRight => ">>",
            Self::Less => "<",
            Self::Greater => ">",
            Self::LessOrEqual => "<=",
            Self::GreaterOrEqual => ">=",
            Self::Equals => "==",
            Self::NotEquals => "!=",
            Self::BitwiseAnd => "&",
            Self::BitwiseXor => "^",
            Self::BitwiseOr => "|",
            Self::LogicalAnd => "&&",
            Self::LogicalOr => "||",
            Self::Assign => "=",
            Self::AssignMultiply => "*=",
            Self::AssignDivide => "/=",
            Self::AssignModulo => "%=",
            Self::AssignPlus => "+=",
            Self::AssignMinus => "-=",
            Self::AssignShiftLeft => "<<=",
            Self::AssignShiftRight => ">>=",
            Self::AssignBitwiseAnd => "&=",
            Self::AssignBitwiseXor => "^=",
            Self::AssignBitwiseOr => "|=",
        }
        .to_string()
    }
}

impl WriteString for BinaryOperatorExpression {
    fn write_string(&self) -> String {
        let lhs = self.lhs.write_string();
        let rhs = self.rhs.write_string();

        match self.operator.node {
            BinaryOperator::Index => format!("({})[{}]", lhs, rhs),
            _ => format!("({}) {} ({})", lhs, self.operator.write_string(), rhs),
        }
    }
}

impl WriteString for ConditionalExpression {
    fn write_string(&self) -> String {
        format!(
            "({}) ? ({}) : ({})",
            self.condition.write_string(),
            self.then_expression.write_string(),
            self.else_expression.write_string()
        )
    }
}

impl WriteString for CastExpression {
    fn write_string(&self) -> String {
        format!(
            "({})({})",
            self.type_name.write_string(),
            self.expression.write_string()
        )
    }
}

impl WriteString for Expression {
    fn write_string(&self) -> String {
        match self {
            Self::Identifier(ident) => ident.write_string(),
            Self::Constant(con) => con.write_string(),
            Self::StringLiteral(_) => unimplemented!("Expression::StringLiteral"),
            Self::GenericSelection(_) => unimplemented!("Expression::GenericSelection"),
            Self::Member(member) => member.write_string(),
            Self::Call(call) => call.write_string(),
            Self::SizeOfTy(soty) => soty.write_string(),
            Self::SizeOfVal(soval) => soval.write_string(),
            Self::AlignOf(alignof) => alignof.write_string(),
            Self::UnaryOperator(unary) => unary.write_string(),
            Self::BinaryOperator(binary) => binary.write_string(),
            Self::Conditional(conditional) => conditional.write_string(),
            Self::Cast(cast) => cast.write_string(),
            Self::Comma(exprs) => {
                let exprs = exprs
                    .iter()
                    .map(|e| e.write_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("({})", exprs)
            }
            Self::CompoundLiteral(_) => unimplemented!("Expression::CompoundLiteral"),
            Self::OffsetOf(_) => unimplemented!("Expression::OffsetOf"),
            Self::VaArg(_) => unimplemented!("Expression::VaArg"),
            Self::Statement(_) => unimplemented!("Expression::Statement"),
        }
    }
}

impl WriteString for InitializerListItem {
    fn write_string(&self) -> String {
        self.initializer.write_string()
    }
}

impl WriteString for Initializer {
    fn write_string(&self) -> String {
        match self {
            Self::Expression(expr) => expr.write_string(),
            Self::List(initlist) => {
                let list =
                    initlist
                    .iter()
                    .map(|item| item.write_string())
                    .collect::<Vec<_>>()
                    .join(", ");

                format!("{{{}}}", list)
            }
        }
    }
}

impl WriteString for InitDeclarator {
    fn write_string(&self) -> String {
        match &self.initializer {
            Some(initializer) => format!(
                "{} = {}",
                self.declarator.write_string(),
                initializer.write_string()
            ),
            None => self.declarator.write_string(),
        }
    }
}

impl WriteString for Declaration {
    fn write_string(&self) -> String {
        let specifiers = self.specifiers.iter().map(|s| s.write_string()).collect::<Vec<_>>().join(" ");
        let declarators = self.declarators.iter().map(|d| d.write_string()).collect::<Vec<_>>().join(", ");
        if declarators.is_empty() {
            specifiers
        } else {
            format!("{} {}", specifiers, declarators)
        }
    }
}

impl WriteLine for Declaration {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "{};", self.write_string())
    }
}

impl WriteString for Label {
    fn write_string(&self) -> String {
        match self {
            Self::Identifier(ident) => format!("{}:", ident.write_string()),
            Self::Case(expr) => format!("case {}:", expr.write_string()),
            Self::CaseRange(range) => format!(
                "case {} ... {}:",
                range.node.low.write_string(),
                range.node.high.write_string()
            ),
            Self::Default => "default:".to_string(),
        }
    }
}

impl WriteString for ForInitializer {
    fn write_string(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Expression(expr) => expr.write_string(),
            Self::Declaration(decl) => decl.write_string(),
            Self::StaticAssert(_) => unimplemented!("ForInitializer::StaticAssert"),
        }
    }
}

impl WriteLine for BlockItem {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        match self {
            Self::Declaration(decl) => decl.write_line(indent, write),
            Self::StaticAssert(_) => unimplemented!("BlockItem::StaticAssert"),
            Self::Statement(stmt) => stmt.write_line(indent, write),
        }
    }
}

fn write_body(statement: &Node<Statement>, indent: usize, write: &mut dyn Write) -> Result<()> {
    match statement.node {
        Statement::Compound(_) => statement.write_line(indent, write),
        _ => statement.write_line(indent + 1, write),
    }
}

impl WriteLine for LabeledStatement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "{}", self.label.write_string())?;
        write_body(&self.statement, indent, write)
    }
}

impl WriteLine for IfStatement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "if ({})", self.condition.write_string())?;
        write_body(&self.then_statement, indent, write)?;

        if let Some(else_statement) = &self.else_statement {
            write_indent(indent, write)?;
            writeln!(write, "else")?;
            write_body(else_statement, indent, write)?;
        }

        Ok(())
    }
}

impl WriteLine for SwitchStatement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "switch ({})", self.expression.write_string())?;
        write_body(&self.statement, indent, write)
    }
}

impl WriteLine for WhileStatement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "while ({})", self.expression.write_string())?;
        write_body(&self.statement, indent, write)
    }
}

impl WriteLine for DoWhileStatement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(write, "do")?;
        write_body(&self.statement, indent, write)?;
        write_indent(indent, write)?;
        writeln!(write, "while ({});", self.expression.write_string())
    }
}

impl WriteLine for ForStatement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        write_indent(indent, write)?;
        writeln!(
            write,
            "for ({}; {}; {})",
            self.initializer.write_string(),
            self.condition.write_string(),
            self.step.write_string()
        )?;
        write_body(&self.statement, indent, write)
    }
}

impl WriteLine for Statement {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        match self {
            Self::Labeled(stmt) => stmt.write_line(indent, write),
            Self::Compound(items) => {
                write_indent(indent, write)?;
                writeln!(write, "{{")?;
                for item in items {
                    item.write_line(indent + 1, write)?;
                }
                write_indent(indent, write)?;
                writeln!(write, "}}")
            }
            Self::Expression(expr) => {
                write_indent(indent, write)?;
                writeln!(write, "{};", expr.write_string())
            }
            Self::If(stmt) => stmt.write_line(indent, write),
            Self::Switch(stmt) => stmt.write_line(indent, write),
            Self::While(stmt) => stmt.write_line(indent, write),
            Self::DoWhile(stmt) => stmt.write_line(indent, write),
            Self::For(stmt) => stmt.write_line(indent, write),
            Self::Goto(ident) => {
                write_indent(indent, write)?;
                writeln!(write, "goto {};", ident.write_string())
            }
            Self::Continue => {
                write_indent(indent, write)?;
                writeln!(write, "continue;")
            }
            Self::Break => {
                write_indent(indent, write)?;
                writeln!(write, "break;")
            }
            Self::Return(expr) => {
                write_indent(indent, write)?;
                match expr {
                    Some(expr) => writeln!(write, "return {};", expr.write_string()),
                    None => writeln!(write, "return;"),
                }
            }
            Self::Asm(_) => unimplemented!("Statement::Asm"),
        }
    }
}
impl WriteLine for FunctionDefinition {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        let specifiers = self
            .specifiers
            .iter()
            .map(|s| s.write_string())
            .collect::<Vec<_>>()
            .join(" ");

        write_indent(indent, write)?;
        writeln!(write, "{} {}", specifiers, self.declarator.write_string())?;
        self.statement.write_line(indent, write)
    }
}

impl WriteLine for ExternalDeclaration {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        match self {
            Self::Declaration(decl) => decl.write_line(indent, write),
            Self::StaticAssert(_) => unimplemented!("ExternalDeclaration::StaticAssert"),
            Self::FunctionDefinition(fdef) => fdef.write_line(indent, write),
        }
    }
}

impl WriteLine for TranslationUnit {
    fn write_line(&self, indent: usize, write: &mut dyn Write) -> Result<()> {
        for decl in &self.0 {
            decl.write_line(indent, write)?;
            writeln!(write)?;
        }

        Ok(())
    }
}
