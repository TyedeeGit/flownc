pub struct Program {
    pub definitions: Vec<Declaration>
}

pub enum Declaration {
    Def(Definition),
    Import {
        item: ScopedIdentifier
    }
}

pub struct Definition {
    pub value: TypedExpression,
    pub name: Identifier
}

pub struct Identifier {
    as_str: Box<str>
}

pub struct ScopedIdentifier {
    pub path: Vec<Identifier>
}

pub struct TypeKeyword;

pub struct TypedExpression {
    pub type_expr: Box<Expression>,
    pub val_expr: Box<Expression>
}

pub enum Statement {
    Decl(Declaration),
    Expr(Box<Expression>)
}

pub struct BlockExpression {
    pub statements: Vec<Statement>,
    pub trailing_expr_option: Option<Box<Expression>>
}

pub struct Binding {
    pub type_expr: Box<Expression>,
    pub pattern: Pattern
}

pub struct ApplicationExpression {
    pub arg_expr: Box<Expression>,
    pub func_expr: Box<Expression>
}

pub enum Pattern {
    Product {
        patterns: Vec<Box<Pattern>>
    },
    CoSum {
        patterns: Vec<Box<Pattern>>
    },
    Simple {
        name: Identifier
    }
}

pub enum PassedBy {
    Share,
    Borrow,
    Force
}

pub struct PassedExpression {
    pub inner_expr: Box<Expression>,
    pub passed_by: PassedBy
}

pub struct ProductTypeCons {
    pub field_type_exprs: Vec<Binding>
}

pub struct CoProductTypeCons {
    pub thread_type_exprs: Vec<Binding>
}

pub struct CoSumTypeCons {
    pub branch_type_exprs: Vec<Binding>
}

pub struct SumTypeCons {
    pub variant_type_exprs: Vec<Binding>
}

pub struct FunctionTypeCons {
    pub arg_type_exprs: Vec<Binding>,
    pub capture_by: Option<PassedBy>,
    pub return_type_expr: Box<Expression>
}

pub struct PassedTypeCons {
    pub inner_type_expr: Box<Expression>,
    pub passed_by: PassedBy
}

pub enum TypeConsExpression {
    ProductType(ProductTypeCons),
    CoProductType(CoProductTypeCons),
    CoSumType(CoSumTypeCons),
    SumType(SumTypeCons),
    FunctionType(FunctionTypeCons),
    PassedType(PassedTypeCons),
    Type(TypeKeyword)
}

pub struct ProductCons {
    pub field_exprs: Vec<Box<Expression>>
}

pub struct CoProductCons {
    pub thread_exprs: Vec<Box<Expression>>
}

pub struct CoSumCons {
    pub branch_exprs: Vec<Box<Expression>>
}

pub struct SumCons {
    pub variant: u64,
    pub payload_expr: Box<Expression>
}

pub enum ConsExpression {
    Product(ProductCons),
    CoProduct(CoProductCons),
    CoSum(CoSumCons),
    Sum(SumCons)
}

pub enum Expression {
    Passed(PassedExpression),
    Cons(ConsExpression),
    Application(ApplicationExpression),
    TypeCons(TypeConsExpression),
    Block(BlockExpression),
    Id(ScopedIdentifier)
}

impl Identifier {

}