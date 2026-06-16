use string_interner::backend;
use crate::parser;

pub struct Program {
    pub declarations: Vec<Declaration>
}

pub enum Declaration {
    Def {
        def: Definition,
        is_exported: bool,
        is_incomplete: bool,
    },
    Expr(Box<Expression>),
    Import {
        item: ScopedIdentifier,
    }
}

pub struct Definition {
    pub value: TypedExpression,
    pub name: Identifier,
}

pub struct Identifier {
    pub symbol: <parser::Backend as backend::Backend>::Symbol,
}

pub struct ScopedIdentifier {
    pub path: Vec<Identifier>,
}

pub struct TypeKeyword;

pub struct TypedExpression {
    pub type_expr: Box<Expression>,
    pub val_expr: Box<Expression>,
}

pub enum Statement {
    Decl(Declaration),
    Expr(Box<Expression>),
}

pub struct BlockExpression {
    pub statements: Vec<Statement>,
    pub trailing_expr_option: Option<Box<Expression>>,
}

pub struct Binding {
    pub type_expr: Box<Expression>,
    pub pattern: Pattern,
}

pub struct ApplicationExpression {
    pub arg_expr: Box<Expression>,
    pub func_expr: Box<Expression>,
}

pub enum Pattern {
    Compound {
        patterns: Vec<Box<Pattern>>,
    },
    Simple {
        name: Identifier,
    }
}

pub enum PassedBy {
    Share,
    Borrow,
}

pub struct PassedExpression {
    pub inner_expr: Box<Expression>,
    pub passed_by: PassedBy,
}

pub struct TupleTypeCons {
    pub field_type_exprs: Vec<Binding>,
}

pub struct ProcessTypeCons {
    pub thread_type_exprs: Vec<Binding>,
}

pub struct ChoiceTypeCons {
    pub branch_type_exprs: Vec<Binding>,
}

pub struct ChooserTypeCons {
    pub variant_type_exprs: Vec<Binding>,
}

pub struct FunctionTypeCons {
    pub arg_type_exprs: Vec<Binding>,
    pub capture_by: Option<PassedBy>,
    pub return_type_expr: Box<Expression>,
}

pub struct PassedTypeCons {
    pub inner_type_expr: Box<Expression>,
    pub passed_by: PassedBy,
}

pub enum TypeConsExpression {
    ProductType(TupleTypeCons),
    CoProductType(ProcessTypeCons),
    CoSumType(ChoiceTypeCons),
    SumType(ChooserTypeCons),
    FunctionType(FunctionTypeCons),
    PassedType(PassedTypeCons),
    Type(TypeKeyword),
}

pub struct ConsPart {
    pub expr: Box<Expression>,
    pub name: Identifier,
}

pub struct ConsExpression {
    pub parts: Vec<ConsPart>,
}

pub enum Expression {
    Passed(PassedExpression),
    Cons(ConsExpression),
    Application(ApplicationExpression),
    TypeCons(TypeConsExpression),
    Block(BlockExpression),
    Id(ScopedIdentifier),
}

impl Identifier {
}