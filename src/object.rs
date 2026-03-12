use std::{cell::RefCell, collections::HashMap, fmt, rc::Rc};

use crate::ast::Expression;

#[derive(Debug, Clone, PartialEq)]
pub enum Object {
    Integer(i32),
    Float(f32),
    Boolean(bool),
    String(String),
    Return(Box<Object>),
    Type {
        name: String,
        inner: Option<Box<Object>>
    },
    Function {
        name: String,
        arguments: Vec<(String, Object)>,
        body: Expression,
        return_type: Option<Box<Object>>,
    },
    Success,
}

pub enum Type {
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Object::Integer(val) => write!(f, "{val}"),
            Object::Float(val) => write!(f, "{val}"),
            Object::Boolean(val) => write!(f, "{val}"),
            Object::String(val) => write!(f, "{val}"),
            Object::Return(val) => write!(f, "Return {val}"),
            Object::Type { name, inner } => {
                match inner {
                    Some(t) => write!(f, "{name}<{t}>"),
                    None => write!(f, "{name}"),
                }
            },
            Object::Function { name, arguments, body: _, return_type } => {
                let args = arguments.iter().map(|(s, t)| format!("{s}: {t}")).collect::<Vec<String>>().join(", ");
                match return_type {
                    Some(t) => write!(f, "{name}({args}) -> {t}"),
                    None => write!(f, "{name}({args})"),
                }
            }
            Object::Success => write!(f, ""),
        }
    }
}

impl Object {
    pub fn kind(&self) -> String {
        match self {
            Object::Integer(_) => format!("i32"),
            Object::Float(_) => format!("f32"),
            Object::Boolean(_) => format!("bool"),
            Object::String(_) => format!("String"),
            Object::Return(_) => format!("Return"),
            Object::Type {..} => format!("Type"),
            Object::Function {..} => format!("Function"),
            Object::Success => format!("Success"),
        }
    }

    pub fn get_type(&self) -> Object {
        match self {
            _ => Object::Type { name: self.kind(), inner: None },
        }
    }
}

pub const TRUE: Object = Object::Boolean(true);
pub const FALSE: Object = Object::Boolean(false);

pub fn get_boolean_object(val: bool) -> Object {
    match val {
        true => TRUE,
        false => FALSE,
    }
}

pub type EnvRef = Rc<RefCell<Environment>>;

pub struct Environment {
    values: HashMap<String, Variable>,
    enclosing: Option<EnvRef>,
}

impl Environment {
    pub fn new() -> EnvRef {
        Rc::new(RefCell::new(Environment { 
            values: HashMap::new(),
            enclosing: None,
        }))
    }

    pub fn new_with_enclosing(enclosing: EnvRef) -> EnvRef {
        Rc::new(RefCell::new(Environment { 
            values: HashMap::new(),
            enclosing: Some(enclosing),
        }))
    }

    pub fn define(&mut self, name: String, value: Variable) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Option<Variable> {
        if let Some(value) = self.values.get(name) {
            Some(value.clone())
        } else if let Some(enclosing) = &self.enclosing {
            enclosing.borrow().get(name)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
pub struct Variable {
    pub mutable: bool,
    pub vtype: Object,
    pub value: Object,
}

impl fmt::Display for Variable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Variable {
    pub fn new(value: Object, mutable: bool, vtype: Object) -> Variable {
        Variable { mutable, vtype, value }
    }
}
