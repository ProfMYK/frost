use std::fmt;

use crate::tokenizer::Token;

pub struct Program {
    pub statements: Vec<Statement>
}

impl Program {
    pub fn new(statements: Vec<Statement>) -> Program {
        Program { statements }
    }
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = self.statements.iter().map(|s| format!("{s}")).collect::<Vec<String>>().join("\n");
        write!(f, "{msg}")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Prefix { op: Token, right: Box<Expression> },
    Grouped { expression: Box<Expression> },
    Infix { left: Box<Expression>, op: Token, right: Box<Expression> },
    Block { statements: Vec<Statement> },
    Function { 
        name: String, 
        args: Vec<(String, Expression)>, 
        body: Box<Expression>,
        return_type: Option<Box<Expression>>,
    },
    Call {
        name: Box<Expression>,
        args: Vec<Expression>,
    },
    Type {
        name: String,
        inner: Option<Box<Expression>>
    },

    Assign { name: String, expression: Box<Expression> },
    Boolean(bool),
    String(String),
    Identifier(String),
    Float(f32),
    Integer(i32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Expression { expression: Expression },
    Return { expression: Expression }, // return {exp};
    If { condition: Expression, consequence: Expression, alternative: Option<Expression> },
    Let { name: String, value_type: Option<Expression>, expression: Expression, mutability: bool }, // let {name}: {type} = {exp};
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expression::Grouped{ expression } => write!(f, "(Grouped: {expression})"),
            Expression::Prefix{ op, right } => write!(f, "(Prefix: {op}{right})"),
            Expression::Infix{ left, op, right } => write!(f, "(Infix: {left} {op} {right})"),
            Expression::Block { statements } => {
                let msg = statements.iter().map(|s| format!("{s}")).collect::<Vec<String>>().join("\n");
                write!(f, "(Block: {{\n{msg}}})")
            }
            Expression::Function { name, args, body, return_type } => {
                let msg = args.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<String>>().join(", ");
                match return_type {
                    Some(ret) => write!(f, "(Function: {name}({msg}) -> {ret} {{\n{body}}})"),
                    None => write!(f, "(Function: {name}({msg}) {{\n{body}}})"),
                }
            }
            Expression::Call { name, args } => {
                let msg = args.iter().map(|n| format!("{n}")).collect::<Vec<String>>().join(", ");
                write!(f, "(Call {name}: ({msg}))")
            }
            Expression::Type { name, inner } => {
                match inner {
                    Some(inner_name) => write!(f, "(Type: {name}<{inner_name}>)"),
                    None => write!(f, "(Type: {name})"),
                }
            }
            Expression::Assign { name, expression } => write!(f, "(Assign: {name} = {expression})"),
            Expression::Boolean(val) => write!(f, "(Boolean: {val})"),
            Expression::String(val) => write!(f, "(String: \"{val}\")"),
            Expression::Float(val) => write!(f, "(Float: {val})"),
            Expression::Integer(val) => write!(f, "(Integer: {val})"),
            Expression::Identifier(val) => write!(f, "(Identifier: {val})"),
        }
    }
}

impl fmt::Display for Statement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Statement::Expression { expression } => write!(f, "{expression}"),
            Statement::Return { expression } => write!(f, "(Return: {expression})"),
            Statement::If { condition, consequence, alternative } => {
                match alternative {
                    Some(alt) => write!(f, "(If: {condition}\n{consequence})\n(Else:\n{alt})"),
                    None => write!(f, "(If: {condition}\n{consequence})"),
                }
            }
            Statement::Let { name, value_type, expression, mutability } => {
                match value_type {
                    Some(t) => write!(f, "(Let (Mut: {mutability}) {name}: {t} = {expression})"),
                    None => write!(f, "(Let (Mut: {mutability}) {name} = {expression})"),
                }
            },
        }
    }
}
