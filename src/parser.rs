use thiserror::Error;

use crate::tokenizer::Token;
use crate::ast::*;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("Unexpected token, EXPECTED: {expected}, GOT: {got}")]
    UnExpectedToken{ expected: Token, got: Token },
    #[error("Invalid type {0}")]
    InvalidType(Token),
    #[error("Unexpected end of file")]
    UnexpectedEOF,
    #[error("No {function} function found for {token}")]
    NotFound { function: String, token: Token },
}

impl ParserError {
    fn expected(expected: Token, got: Token) -> ParserError {
        ParserError::UnExpectedToken { expected, got }
    }
}
         
enum Precedence {
    Lowest = 1,
    AndOr,
    Equals,
    LessGreaterEquals,
    LessGreater,
    AddSub,
    MulDiv,
    Prefix,
    Call,
    Assign,
}

impl Precedence {
    fn get_precedence(token: &Token) -> Precedence {
        match token {
            Token::Add | Token::Sub => Precedence::AddSub,
            Token::Mul | Token::Div => Precedence::MulDiv,
            Token::Eq | Token::NotEq => Precedence::Equals,
            Token::LessThan | Token::GreaterThan => Precedence::LessGreater,
            Token::GreaterThanEqual | Token::LessThanEqual => Precedence::LessGreaterEquals,
            Token::And | Token::Or => Precedence::AndOr,
            Token::LParen => Precedence::Call,
            Token::Assign => Precedence::Assign,
            _ => Precedence::Lowest,
        }
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    current_token: Token,
    peak_token: Token,
    current: usize,
}

macro_rules! parse_on_match {
    ($parser:expr, $expected:path) => {
        match $parser.current_token {
            $expected => $parser.parse_expression(Precedence::Lowest as i32),
            _ => Err(ParserError::expected($expected, $parser.current_token.clone())),
        }?
    };
}

macro_rules! expect_token {
    ($parser:expr, $expected:path) => {
        if $parser.current_token != $expected {
            return Err(ParserError::expected($expected, $parser.current_token.clone()))
        }
    };
}

macro_rules! parse_identifier {
    ($parser:expr, $err_msg:expr) => {
        match &$parser.current_token {
            Token::Identifier(val) => Ok(Expression::Identifier(val.clone())),
            _ => Err(ParserError::expected(
                Token::Identifier($err_msg.to_string()), 
                $parser.current_token.clone()
            ))
        }?
    };
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser {
            tokens: tokens.clone(),
            current_token: tokens.get(0).unwrap().clone(),
            peak_token: tokens.get(1).unwrap().clone(),
            current: 0,
        }
    }

    fn next_token(&mut self) -> Result<(), ParserError> {
        self.current += 1;
        match (self.tokens.get(self.current), self.tokens.get(self.current + 1)) {
            (Some(cur), Some(peak)) => {
                self.current_token = cur.clone();
                self.peak_token = peak.clone();
                Ok(())
            },
            (Some(cur), None) => {
                self.current_token = cur.clone();
                self.peak_token = Token::EOF;
                Ok(())
            }
            _ => {
                self.current_token = Token::EOF;
                self.peak_token = Token::EOF;
                Err(ParserError::UnexpectedEOF)
            },
        }
    }

    pub fn parse_program(&mut self) -> Result<Program, ParserError> {
        let mut statements = Vec::new();
        while self.current_token != Token::EOF {
            match self.current_token {
                Token::SemiColon => {},
                _ => {
                    let expression = self.parse_statement()?;
                    statements.push(expression);
                },
            }
            let _ = self.next_token();
        }

        Ok(Program::new(statements))
    }

    fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        match &self.current_token {
            Token::Return => self.parse_return_statement(),
            Token::Let => self.parse_let_statement(),
            Token::If => self.parse_if_statement(),
            _ => self.parse_expression_statement()
        }
    }

    fn parse_type(&mut self) -> Result<Expression, ParserError> {
        self.next_token()?;
        let name = match &self.current_token {
            Token::Identifier(val) => Ok(val),
            _ => Err(ParserError::expected(
                    Token::Identifier("name of the variable".to_string()), 
                    self.current_token.clone()
            ))
        }?.to_owned();
        let mut inner = None;
        if self.peak_token == Token::LessThan {
            self.next_token()?;
            inner = Some(Box::new(self.parse_type()?));
            self.next_token()?;
            expect_token!(self, Token::GreaterThan);
        }

        Ok(Expression::Type { name, inner })
    }


    fn parse_let_statement(&mut self) -> Result<Statement, ParserError> {
        self.next_token()?;

        let mut mutability = false;
        if self.current_token == Token::Mut {
            mutability = true;
            self.next_token()?;
        }

        let name = match &self.current_token {
            Token::Identifier(val) => Ok(val),
            _ => Err(ParserError::expected(
                Token::Identifier("name of the variable".to_string()), 
                self.current_token.clone()
            ))
        }?.to_owned();

        self.next_token()?;
        let mut value_type = None;
        if self.current_token == Token::Colon {
            value_type = Some(self.parse_type()?);
            self.next_token()?;
        }

        expect_token!(self, Token::Assign);
        self.next_token()?;
        let expression = self.parse_expression(Precedence::Lowest as i32)?;

        Ok(Statement::Let { name, value_type, expression, mutability })
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParserError> {
        self.next_token()?;
        let expression = self.parse_expression(Precedence::Lowest as i32)?;
        Ok(Statement::Return{ expression: expression })
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParserError> {
        let expression = self.parse_expression(Precedence::Lowest as i32)?;
        if self.current_token == Token::SemiColon {
            self.next_token()?;
        }

        Ok(Statement::Expression{ expression: expression })
    }

    fn parse_expression(&mut self, precedence: i32) -> Result<Expression, ParserError> {
        let mut left = match &self.current_token {
            Token::Not | Token::Sub => self.parse_prefix_expression(),
            Token::LParen => self.parse_grouped_expression(),
            Token::LCurlyBracet => self.parse_block_expression(),
            Token::Fn => self.parse_function_expression(),
            Token::Identifier(val) => Ok(Expression::Identifier(val.clone())),
            Token::String(val) => Ok(Expression::String(val.clone())),
            Token::Float(val) => {
                match val.parse::<f32>() {
                    Ok(val) => Ok(Expression::Float(val)),
                    Err(_) => Err(ParserError::InvalidType(self.current_token.clone()))
                }
            },
            Token::Integer(val) => {
                match val.parse::<i32>() {
                    Ok(val) => Ok(Expression::Integer(val)),
                    Err(_) => Err(ParserError::InvalidType(self.current_token.clone()))
                }
            },
            Token::True => Ok(Expression::Boolean(true)),
            Token::False => Ok(Expression::Boolean(false)),
            _ => Err(ParserError::NotFound { function: format!("PREFIX"), token: self.current_token.clone() }),
        }?;

        while self.peak_token != Token::SemiColon && precedence < Precedence::get_precedence(&self.peak_token) as i32 {
            self.next_token()?;
            left = match self.current_token {
                Token::Add | Token::Mul | Token::Sub | Token::Div
                    | Token::LessThanEqual | Token::GreaterThanEqual 
                    | Token::LessThan | Token::GreaterThan 
                    | Token::Eq | Token::NotEq 
                    | Token::And | Token::Or => self.parse_infix_expression(left),
                Token::LParen => self.parse_call_expression(left),
                Token::Assign => self.parse_assign(left),
            _ => Err(ParserError::NotFound { function: format!("INFIX"), token: self.current_token.clone() }),
            }?;
        }

        Ok(left)
    }

    fn parse_assign(&mut self, left: Expression) -> Result<Expression, ParserError> {
        let name = match left {
            Expression::Identifier(val) => Ok(val),
            _ => Err(ParserError::expected(
                Token::Identifier("name of the variable".to_string()), 
                self.current_token.clone()
            ))
        }?.to_owned();

        self.next_token()?;
        let expression = self.parse_expression(Precedence::Lowest as i32)?;

        Ok(Expression::Assign { name, expression: Box::new(expression) })
    }

    fn parse_call_expression(&mut self, left: Expression) -> Result<Expression, ParserError> {
        let args = self.parse_call_arguments()?;
        Ok(Expression::Call { name: Box::new(left), args })
    }
    
    fn parse_call_arguments(&mut self) -> Result<Vec<Expression>, ParserError> {
        expect_token!(self, Token::LParen);
        self.next_token()?;
        if self.current_token == Token::RParen {
            return Ok(Vec::new());
        }

        let mut args = Vec::new();

        let arg = self.parse_expression(Precedence::Lowest as i32)?;
        self.next_token()?;
        args.push(arg);

        while self.current_token == Token::Comma {
            self.next_token()?;
            let arg = self.parse_expression(Precedence::Lowest as i32)?;
            self.next_token()?;
            args.push(arg);
        }
    
        expect_token!(self, Token::RParen);

        Ok(args)
    }

    fn parse_function_expression(&mut self) -> Result<Expression, ParserError> {
        self.next_token()?;
        let name = match &self.current_token {
            Token::Identifier(val) => Ok(val),
            _ => Err(ParserError::expected(
                Token::Identifier("name of the function".to_string()), 
                self.current_token.clone()
            ))
        }?.to_owned();

        self.next_token()?;
        let args = self.parse_function_arguments()?;
        
        let return_type = match self.current_token {
            Token::Forward => {
                self.next_token()?;
                let ident = parse_identifier!(self, format!("return type of the function {name}"));
                self.next_token()?;
                Some(Box::new(ident))
            },
            _ => None
        };
    
        let body = self.parse_block_expression()?;

        Ok(Expression::Function { 
            name: name, 
            args, 
            body: Box::new(body), 
            return_type
        })
    }

    fn parse_function_argument(&mut self) -> Result<(String, Expression), ParserError> {
        let name = match &self.current_token {
            Token::Identifier(val) => Ok(val),
            _ => Err(ParserError::expected(
                Token::Identifier("name of the argument".to_string()), 
                self.current_token.clone()
            ))
        }?.to_owned();
        self.next_token()?;
        expect_token!(self, Token::Colon);
        self.next_token()?;
        let arg_type = parse_identifier!(self, "type of the argument");
        self.next_token()?;
        Ok((name, arg_type))
    }

    fn parse_function_arguments(&mut self) -> Result<Vec<(String, Expression)>, ParserError> {
        expect_token!(self, Token::LParen);
        self.next_token()?;
        if self.current_token == Token::RParen {
            return Ok(Vec::new());
        }

        let mut args = Vec::new();

        let arg = self.parse_function_argument()?;
        args.push(arg);

        while self.current_token == Token::Comma {
            self.next_token()?;
            let arg = self.parse_function_argument()?;
            args.push(arg);
        }

        expect_token!(self, Token::RParen);
        self.next_token()?;

        Ok(args)
    }

    fn parse_if_statement(&mut self) -> Result<Statement, ParserError> {
        self.next_token()?;
        let condition = self.parse_expression(Precedence::Lowest as i32)?;
        self.next_token()?;
        let consequence = parse_on_match!(self, Token::LCurlyBracet);
        
        let mut alternative = None;
        if self.current_token == Token::Else {
            self.next_token()?;
            alternative = Some(parse_on_match!(self, Token::LCurlyBracet));
        }

        Ok(Statement::If { 
            condition: condition, 
            consequence: consequence,
            alternative: alternative,
        })
    }

    fn parse_block_expression(&mut self) -> Result<Expression, ParserError> {
        expect_token!(self, Token::LCurlyBracet);
        self.next_token()?;
        let mut statements = Vec::new();
        while self.peak_token != Token::RCurlyBracet {
            match self.current_token {
                Token::SemiColon => {},
                _ => {
                    let statement = self.parse_statement()?;
                    statements.push(statement);
                },
            }
            self.next_token()?;
        }

        self.next_token()?;
        Ok(Expression::Block { statements })
    }

    fn parse_grouped_expression(&mut self) -> Result<Expression, ParserError> {
        self.next_token()?;
        let expression = self.parse_expression(Precedence::Lowest as i32)?;
        self.next_token()?;

        expect_token!(self, Token::RParen);
       
        Ok(Expression::Grouped { expression: Box::new(expression) })
    }

    fn parse_infix_expression(&mut self, left: Expression) -> Result<Expression, ParserError> {
        let op = self.current_token.clone();
        self.next_token()?;
        let right = self.parse_expression(Precedence::get_precedence(&op) as i32)?;

        Ok(Expression::Infix { left: Box::new(left), op, right: Box::new(right) })
    }

    fn parse_prefix_expression(&mut self) -> Result<Expression, ParserError> {
        let op = self.current_token.clone();
        self.next_token()?;
        let right = self.parse_expression(Precedence::Prefix as i32)?;

        Ok(Expression::Prefix { op, right: Box::new(right) })
    }
}
