mod tree;

use string_interner::backend::StringBackend;
use string_interner::StringInterner;
use winnow::error::{ContextError, ErrMode, ParserError};
use winnow::{Stateful, prelude::*};
use winnow::combinator::{alt, delimited, opt, repeat, separated, seq, todo};
use winnow::ascii::{multispace0, multispace1, take_escaped, till_line_ending, alphanumeric0};
use winnow::stream::AsChar;
use winnow::token::{any, take_till, take_until, take_while};
use strum::{Display, EnumIter, IntoEnumIterator};
use tree::*;

type Backend = StringBackend;

#[derive(Debug, Default)]
pub struct ParserState {
    interner: StringInterner<Backend>,
}

#[derive(Display, EnumIter)]
pub enum Keywords {
    #[strum(to_string = "required")]
    Required,
    #[strum(to_string = "exported")]
    Exported,
    #[strum(to_string = "re-exported")]
    ReExported,
    #[strum(to_string = "incomplete")]
    Incomplete,
}

pub fn is_keyword(string: &str) -> bool {
    Keywords::iter().any(|keyword| string == keyword.to_string())
}

pub fn as_stateful<'a, Output, ParseNext>(mut parser: ParseNext) -> impl Parser<
    Stateful<&'a str, ParserState>, 
    Output, 
    ErrMode<ContextError>
> where
    ParseNext: Parser<&'a str, Output, ErrMode<ContextError>> 
{
    move |input: &mut Stateful<_, _>| parser.parse_next(&mut input.input)
}

pub fn parse_line_comment(input: &mut &str) -> ModalResult<()> {
    seq!(
        _: "//", 
        _: till_line_ending
    ).parse_next(input)
}

pub fn parse_multiline_comment(input: &mut &str) -> ModalResult<()> {
    seq!(
        _: "/*", 
        _: take_until(0.., "*/"),
        _: "*/"
    ).parse_next(input)
}

pub fn parse_effective_multispace1(input: &mut &str) -> ModalResult<()> {
    alt((
        multispace1.map(|_| ()), 
        parse_multiline_comment
    )).parse_next(input)
}

pub fn parse_effective_multispace0(input: &mut &str) -> ModalResult<()> {
    opt(parse_effective_multispace1).parse_next(input).map(|_| ())
}

pub fn padded<'a, Output, ParseNext>(parser: ParseNext) -> impl Parser<
    Stateful<&'a str, ParserState>, 
    Output, 
    ErrMode<ContextError>
> where
    ParseNext: Parser<Stateful<&'a str, ParserState>, Output, ErrMode<ContextError>>
{
    delimited(
        as_stateful(parse_effective_multispace0), 
        parser, 
        as_stateful(parse_effective_multispace0)
    )
}

pub fn is_first_ident_char(ch: char) -> bool {
    AsChar::is_alpha(ch) || ch == '_'
}

pub fn is_ident_char(ch: char) -> bool {
    AsChar::is_alphanum(ch) || ch == '_'
}

pub fn parse_ident(input: &mut Stateful<&str, ParserState>) -> ModalResult<Identifier> {
    let (first, rest) = seq!(
        take_while(1..=1, is_first_ident_char), 
        take_while(0.., is_ident_char)
    ).parse_next(&mut input.input)?;

    Ok(Identifier { 
        symbol: input.state.interner.get_or_intern([first, rest].join("")),
    })
}

pub fn parse_scoped_ident(input: &mut Stateful<&str, ParserState>) -> ModalResult<ScopedIdentifier> {
    Ok(ScopedIdentifier { 
        path: separated(0.., parse_ident, "::").parse_next(input)? 
    })
}

pub fn parse_expr<'a>(input: &mut Stateful<&str, ParserState>) -> ModalResult<Box<Expression>> {
    todo!()
}

pub fn parse_decl_def(input: &mut Stateful<&str, ParserState>) -> ModalResult<Declaration> {
    Ok(todo(input)?)
}

pub fn parse_decl_expr(input: &mut Stateful<&str, ParserState>) -> ModalResult<Declaration> {
    Ok(todo(input)?)
}

pub fn parse_decl_import(input: &mut Stateful<&str, ParserState>) -> ModalResult<Declaration> {
    Ok(Declaration::Import { 
        item: seq!(
            parse_scoped_ident, 
            _: as_stateful(parse_effective_multispace1), 
            _: Keywords::Required.to_string().as_str(),
        ).parse_next(input)?.0 
    })
}
pub fn parse_decl(input: &mut Stateful<&str, ParserState>) -> ModalResult<Declaration> {
    Ok(padded(seq!(
        padded(alt((parse_decl_def, parse_decl_expr, parse_decl_import))), 
        _: ';'
    )).parse_next(input)?.0)
}

pub fn parse_program(input: &mut Stateful<&str, ParserState>) -> ModalResult<Program> {
    Ok(Program { 
        declarations: repeat(
            0.., 
            parse_decl
        ).parse_next(input)? 
    })
}


