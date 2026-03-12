use thiserror::Error;

use crate::{ast::{Expression, Program, Statement}, tokenizer::Token};
use crate::object::*;

#[derive(Debug, Error)]
pub enum EvalError {
    #[error("Feature Unsupported")]
    Unsupported,
    #[error("Can't do prefix operation \"{op}\" on {:?}", obj)]
    UnsupportedPreix { op: Token, obj: Object },
    #[error("Can't do infix operation \"{op}\" on {:?} {:?}", left, right)]
    InvalidInfix { op: Token, left: Object, right: Object, },
    #[error("Variable {0} not found")]
    VariableNotFound(String),
    #[error("Can't set an {0} to a {1}!")]
    TypeMismatch(Object, Object),
    #[error("Variable {0} is not mutable")]
    VariableNotMutable(String),
}


pub fn eval_program(program: Program, env: EnvRef) -> Result<Object, EvalError> {
    let mut res = Object::Success;

    for statement in program.statements {
        res = eval_statement(statement, env.clone())?;
    }

    Ok(res)
}

fn eval_statement(statement: Statement, env: EnvRef) -> Result<Object, EvalError> {
    match statement {
        Statement::Expression { expression } => eval(expression, env),
        Statement::Let { name, value_type, expression, mutability } => eval_let_statement(name, value_type, expression, mutability, env),
        _ => Err(EvalError::Unsupported),
    }
}

fn eval_assign(name: String, expression: Expression, env: EnvRef) -> Result<Object, EvalError> {
    let value = eval(expression, env.clone())?;
    let mut env_borrow = env.borrow_mut();
    match env_borrow.get(&name) {
        Some(var) => {
            if !var.mutable { 
                return Err(EvalError::VariableNotMutable(name));
            }

            if var.vtype != value.get_type() {
                return Err(EvalError::TypeMismatch(var.vtype, value.get_type()));
            }

            env_borrow.define(name, Variable { mutable: var.mutable, vtype: var.vtype, value });
            Ok(Object::Success)
        }
        None => Err(EvalError::VariableNotFound(name)),
    }
}

fn eval_let_statement(name: String, value_type: Option<Expression>, expression: Expression, mutability: bool, env: EnvRef) -> Result<Object, EvalError> {
    let value = eval(expression, env.clone())?;
    match value_type {
        Some(vtype) => {
            let otype = eval_type(vtype)?;
            if otype != value.get_type() {
                return Err(EvalError::TypeMismatch(value.get_type(), otype));
            }

            env.borrow_mut().define(name, Variable::new(value.clone(), mutability, otype));
        }
        None => env.borrow_mut().define(name, Variable::new(value.clone(), mutability, value.get_type())),
    }
    Ok(Object::Success)
}

fn eval_type(type_exp: Expression) -> Result<Object, EvalError> {
    match type_exp {
        Expression::Type { name, inner } => {
            let mut inn = None;
            if let Some(i) = inner {
                inn = Some(Box::new(eval_type(*i)?));
            }
            Ok(Object::Type { name, inner: inn })
        }
        _ => Err(EvalError::Unsupported),
    }
}

fn eval(expression: Expression, env: EnvRef) -> Result<Object, EvalError> {
    match expression {
        Expression::Integer(val) => Ok(Object::Integer(val)),
        Expression::Float(val) => Ok(Object::Float(val)),
        Expression::String(val) => Ok(Object::String(val)),
        Expression::Boolean(val) => Ok(get_boolean_object(val)),
        Expression::Identifier(val) => eval_identifier(&val, env),
        Expression::Prefix { op, right } => eval_prefix(op, eval(*right, env)?),
        Expression::Infix { left, op, right } => eval_infix(op, eval(*left, env.clone())?, eval(*right, env)?),
        Expression::Grouped { expression } => eval(*expression, env),
        Expression::Assign { name, expression } => eval_assign(name, *expression, env),
        Expression::Function { name, args, body, return_type } => eval_function(name, args, *body, return_type, env),
        _ => Err(EvalError::Unsupported)
    }
}
fn eval_function(name: String, args: Vec<(String, Expression)>, body: Expression, return_type: Option<Box<Expression>>, env: EnvRef) -> Result<Object, EvalError> {
    let arguments: Vec<(String, Object)> = args.iter().map(|(s, e)| (*s, eval_type(*e)?)).collect();
}

fn eval_identifier(name: &str, env: EnvRef) -> Result<Object, EvalError> {
    match env.borrow().get(name) {
        Some(obj) => Ok(obj.value),
        None => Err(EvalError::VariableNotFound(name.to_string()))
    }
}

fn eval_infix(op: Token, left: Object, right: Object) -> Result<Object, EvalError> {
    match (left.clone(), right.clone()) {
        (Object::Integer(l), Object::Integer(r)) => eval_infix_integer(op, l, r),
        (Object::Float(l), Object::Float(r)) => eval_infix_float(op, l, r),
        (Object::Boolean(l), Object::Boolean(r)) => eval_infix_boolean(op, l, r),
        _ => Err(EvalError::InvalidInfix { op, left, right }),
    }
}

fn eval_infix_boolean(op: Token, left: bool, right: bool) -> Result<Object, EvalError> {
    match op {
        Token::Eq  => Ok(get_boolean_object(left == right)),
        Token::NotEq  => Ok(get_boolean_object(left != right)),
        Token::And  => Ok(get_boolean_object(left && right)),
        Token::Or  => Ok(get_boolean_object(left || right)),
        _ => Err(EvalError::InvalidInfix { op, left: get_boolean_object(left), right: get_boolean_object(right) })
    }
}

fn eval_infix_integer(op: Token, left: i32, right: i32) -> Result<Object, EvalError> {
    match op {
        Token::Add => Ok(Object::Integer(left + right)),
        Token::Sub => Ok(Object::Integer(left - right)),
        Token::Mul => Ok(Object::Integer(left * right)),
        Token::Div => Ok(Object::Integer(left / right)),
        Token::Eq  => Ok(get_boolean_object(left == right)),
        Token::NotEq  => Ok(get_boolean_object(left != right)),
        Token::GreaterThan  => Ok(get_boolean_object(left > right)),
        Token::GreaterThanEqual  => Ok(get_boolean_object(left >= right)),
        Token::LessThan  => Ok(get_boolean_object(left < right)),
        Token::LessThanEqual  => Ok(get_boolean_object(left <= right)),
        _ => Err(EvalError::InvalidInfix { op, left: Object::Integer(left), right: Object::Integer(right) })
    }
}

fn eval_infix_float(op: Token, left: f32, right: f32) -> Result<Object, EvalError> {
    match op {
        Token::Add => Ok(Object::Float(left + right)),
        Token::Sub => Ok(Object::Float(left - right)),
        Token::Mul => Ok(Object::Float(left * right)),
        Token::Div => Ok(Object::Float(left / right)),
        Token::Eq  => Ok(get_boolean_object(left == right)),
        Token::NotEq  => Ok(get_boolean_object(left != right)),
        Token::GreaterThan  => Ok(get_boolean_object(left > right)),
        Token::GreaterThanEqual  => Ok(get_boolean_object(left >= right)),
        Token::LessThan  => Ok(get_boolean_object(left < right)),
        Token::LessThanEqual  => Ok(get_boolean_object(left <= right)),
        _ => Err(EvalError::InvalidInfix { op, left: Object::Float(left), right: Object::Float(right) })
    }
}

fn eval_prefix(op: Token, right: Object) -> Result<Object, EvalError> {
    match op {
        Token::Sub => eval_minus_prefix(right),
        Token::Not => eval_not_prefix(right),
        _ => Err(EvalError::UnsupportedPreix { op, obj: right }),
    }
}

fn eval_not_prefix(val: Object) -> Result<Object, EvalError> {
    match val {
        Object::Boolean(val) => Ok(get_boolean_object(!val)),
        _ => Err(EvalError::UnsupportedPreix { op: Token::Not, obj: val })
    }
}

fn eval_minus_prefix(val: Object) -> Result<Object, EvalError> {
    match val {
        Object::Integer(val) => Ok(Object::Integer(-val)),
        Object::Float(val) => Ok(Object::Float(-val)),
        _ => Err(EvalError::UnsupportedPreix { op: Token::Sub, obj: val })
    }
}
