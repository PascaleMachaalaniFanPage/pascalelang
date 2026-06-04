use crate::ast::{Expr, Literal, Op, Stmt, UnaryOp};
use crate::lexer::{Token, TokenInfo};

pub struct Parser {
    tokens: Vec<TokenInfo>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<TokenInfo>) -> Self {
        Self { tokens, current: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current].token
    }

    fn peek_info(&self) -> &TokenInfo {
        &self.tokens[self.current]
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Token::EOF)
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        &self.tokens[self.current - 1].token
    }

    fn check(&self, token_type: &Token) -> bool {
        if self.is_at_end() {
            return false;
        }
        std::mem::discriminant(self.peek()) == std::mem::discriminant(token_type)
    }

    fn match_token(&mut self, token_types: &[Token]) -> bool {
        for t in token_types {
            if self.check(t) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn consume(&mut self, token_type: &Token, message: &str) -> Result<&Token, String> {
        if self.check(token_type) {
            Ok(self.advance())
        } else {
            let info = self.peek_info();
            Err(format!(
                "Parser Error: {} at line {}, column {}. Found token {:?}",
                message, info.pos.line, info.pos.column, info.token
            ))
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.parse_stmt()?);
        }
        Ok(statements)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        if self.match_token(&[Token::Khayala, Token::NourElShams]) {
            let prev = self.tokens[self.current - 1].token.clone();
            let is_const = matches!(prev, Token::NourElShams);
            self.parse_var_decl(is_const)
        } else if self.match_token(&[Token::Melhem]) {
            self.parse_func_decl()
        } else if self.match_token(&[Token::Iza]) {
            self.parse_if_stmt()
        } else if self.match_token(&[Token::Sahar]) {
            self.parse_while_stmt()
        } else if self.match_token(&[Token::Jarrib]) {
            self.parse_try_catch()
        } else if self.match_token(&[Token::Tazakar]) {
            self.parse_return_stmt()
        } else if self.match_token(&[Token::Khalas]) {
            self.consume(&Token::Semicolon, "Expect ';' after khalas (break)")?;
            Ok(Stmt::Break)
        } else if self.match_token(&[Token::Kammel]) {
            self.consume(&Token::Semicolon, "Expect ';' after kammel (continue)")?;
            Ok(Stmt::Continue)
        } else {
            self.parse_expr_stmt()
        }
    }

    fn parse_var_decl(&mut self, is_const: bool) -> Result<Stmt, String> {
        let name_token = self.advance().clone();
        let name = match name_token {
            Token::Identifier(s) => s,
            _ => {
                let pos = &self.tokens[self.current - 1].pos;
                return Err(format!("Expect variable name at line {}, column {}", pos.line, pos.column));
            }
        };

        self.consume(&Token::Assign, "Expect '=' for variable initialization")?;
        let val = self.parse_expr()?;
        self.consume(&Token::Semicolon, "Expect ';' after variable declaration")?;

        Ok(Stmt::VarDecl {
            name,
            is_const,
            val,
        })
    }

    fn parse_func_decl(&mut self) -> Result<Stmt, String> {
        // Special case: function name can be "sahar_sahar" or standard identifier
        let name_token = self.advance().clone();
        let name = match name_token {
            Token::Identifier(s) => s,
            Token::SaharSahar => "sahar_sahar".to_string(),
            _ => {
                let pos = &self.tokens[self.current - 1].pos;
                return Err(format!("Expect function name at line {}, column {}", pos.line, pos.column));
            }
        };

        self.consume(&Token::OpenParen, "Expect '(' after function name")?;
        let mut params = Vec::new();
        if !self.check(&Token::CloseParen) {
            loop {
                let param_token = self.advance().clone();
                let param_name = match param_token {
                    Token::Identifier(s) => s,
                    _ => return Err("Expect parameter name".to_string()),
                };
                params.push(param_name);
                if !self.match_token(&[Token::Comma]) {
                    break;
                }
            }
        }
        self.consume(&Token::CloseParen, "Expect ')' after parameters")?;

        self.consume(&Token::OpenBrace, "Expect '{' to start function body")?;
        let mut body = Vec::new();
        while !self.check(&Token::CloseBrace) && !self.is_at_end() {
            body.push(self.parse_stmt()?);
        }
        self.consume(&Token::CloseBrace, "Expect '}' to end function body")?;

        Ok(Stmt::FuncDecl { name, params, body })
    }

    fn parse_if_stmt(&mut self) -> Result<Stmt, String> {
        self.consume(&Token::OpenParen, "Expect '(' after iza")?;
        let cond = self.parse_expr()?;
        self.consume(&Token::CloseParen, "Expect ')' after condition")?;

        self.consume(&Token::OpenBrace, "Expect '{' after conditional expression")?;
        let mut then_branch = Vec::new();
        while !self.check(&Token::CloseBrace) && !self.is_at_end() {
            then_branch.push(self.parse_stmt()?);
        }
        self.consume(&Token::CloseBrace, "Expect '}' after then branch")?;

        let mut else_ifs = Vec::new();
        while self.match_token(&[Token::WallaIza]) {
            self.consume(&Token::OpenParen, "Expect '(' after walla_iza")?;
            let elif_cond = self.parse_expr()?;
            self.consume(&Token::CloseParen, "Expect ')' after condition")?;

            self.consume(&Token::OpenBrace, "Expect '{' after walla_iza conditional")?;
            let mut elif_body = Vec::new();
            while !self.check(&Token::CloseBrace) && !self.is_at_end() {
                elif_body.push(self.parse_stmt()?);
            }
            self.consume(&Token::CloseBrace, "Expect '}' after walla_iza branch")?;
            else_ifs.push((elif_cond, elif_body));
        }

        let mut else_branch = None;
        if self.match_token(&[Token::Illa]) {
            self.consume(&Token::OpenBrace, "Expect '{' after illa")?;
            let mut body = Vec::new();
            while !self.check(&Token::CloseBrace) && !self.is_at_end() {
                body.push(self.parse_stmt()?);
            }
            self.consume(&Token::CloseBrace, "Expect '}' after else branch")?;
            else_branch = Some(body);
        }

        Ok(Stmt::If {
            cond,
            then_branch,
            else_ifs,
            else_branch,
        })
    }

    fn parse_while_stmt(&mut self) -> Result<Stmt, String> {
        self.consume(&Token::OpenParen, "Expect '(' after sahar")?;
        let cond = self.parse_expr()?;
        self.consume(&Token::CloseParen, "Expect ')' after condition")?;

        self.consume(&Token::OpenBrace, "Expect '{' after sahar conditional expression")?;
        let mut body = Vec::new();
        while !self.check(&Token::CloseBrace) && !self.is_at_end() {
            body.push(self.parse_stmt()?);
        }
        self.consume(&Token::CloseBrace, "Expect '}' to end sahar loop body")?;

        Ok(Stmt::While { cond, body })
    }

    fn parse_try_catch(&mut self) -> Result<Stmt, String> {
        self.consume(&Token::OpenBrace, "Expect '{' to start jarrib body")?;
        let mut try_body = Vec::new();
        while !self.check(&Token::CloseBrace) && !self.is_at_end() {
            try_body.push(self.parse_stmt()?);
        }
        self.consume(&Token::CloseBrace, "Expect '}' after jarrib body")?;

        self.consume(&Token::Samah, "Expect 'samah' block after jarrib")?;
        self.consume(&Token::OpenParen, "Expect '(' after samah")?;
        let err_token = self.advance().clone();
        let err_name = match err_token {
            Token::Identifier(s) => s,
            _ => return Err("Expect identifier name for caught exception".to_string()),
        };
        self.consume(&Token::CloseParen, "Expect ')' after exception identifier")?;

        self.consume(&Token::OpenBrace, "Expect '{' to start samah block")?;
        let mut catch_body = Vec::new();
        while !self.check(&Token::CloseBrace) && !self.is_at_end() {
            catch_body.push(self.parse_stmt()?);
        }
        self.consume(&Token::CloseBrace, "Expect '}' to close samah block")?;

        Ok(Stmt::TryCatch {
            try_body,
            err_name,
            catch_body,
        })
    }

    fn parse_return_stmt(&mut self) -> Result<Stmt, String> {
        let mut val = None;
        if !self.check(&Token::Semicolon) {
            val = Some(self.parse_expr()?);
        }
        self.consume(&Token::Semicolon, "Expect ';' after return statement")?;
        Ok(Stmt::Return(val))
    }

    fn parse_expr_stmt(&mut self) -> Result<Stmt, String> {
        let expr = self.parse_expr()?;
        self.consume(&Token::Semicolon, "Expect ';' after expression")?;
        match expr {
            Expr::Assign { name, value } => Ok(Stmt::Assign {
                name,
                val: *value,
            }),
            _ => Ok(Stmt::Expr(expr)),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr, String> {
        let expr = self.parse_logical_or()?;

        if self.match_token(&[Token::Assign]) {
            let val = self.parse_assignment()?;
            match expr {
                Expr::Identifier(name) => {
                    return Ok(Expr::Assign {
                        name,
                        value: Box::new(val),
                    });
                }
                _ => return Err("Invalid assignment target".to_string()),
            }
        }

        Ok(expr)
    }

    fn parse_logical_or(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_logical_and()?;

        while self.match_token(&[Token::Or]) {
            let right = self.parse_logical_and()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op: Op::Or,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_equality()?;

        while self.match_token(&[Token::And]) {
            let right = self.parse_equality()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op: Op::And,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_equality(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_comparison()?;

        while self.match_token(&[Token::DoubleAssign, Token::Neq]) {
            let op_tok = self.tokens[self.current - 1].token.clone();
            let op = match op_tok {
                Token::DoubleAssign => Op::Eq,
                Token::Neq => Op::Neq,
                _ => unreachable!(),
            };
            let right = self.parse_comparison()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_term()?;

        while self.match_token(&[Token::Lt, Token::Gt, Token::Lte, Token::Gte]) {
            let op_tok = self.tokens[self.current - 1].token.clone();
            let op = match op_tok {
                Token::Lt => Op::Lt,
                Token::Gt => Op::Gt,
                Token::Lte => Op::Lte,
                Token::Gte => Op::Gte,
                _ => unreachable!(),
            };
            let right = self.parse_term()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_factor()?;

        while self.match_token(&[Token::Plus, Token::Minus]) {
            let op_tok = self.tokens[self.current - 1].token.clone();
            let op = match op_tok {
                Token::Plus => Op::Add,
                Token::Minus => Op::Sub,
                _ => unreachable!(),
            };
            let right = self.parse_factor()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_unary()?;

        while self.match_token(&[Token::Star, Token::Slash]) {
            let op_tok = self.tokens[self.current - 1].token.clone();
            let op = match op_tok {
                Token::Star => Op::Mul,
                Token::Slash => Op::Div,
                _ => unreachable!(),
            };
            let right = self.parse_unary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if self.match_token(&[Token::Not, Token::Minus]) {
            let op_tok = self.tokens[self.current - 1].token.clone();
            let op = match op_tok {
                Token::Not => UnaryOp::Not,
                Token::Minus => UnaryOp::Neg,
                _ => unreachable!(),
            };
            let right = self.parse_unary()?;
            return Ok(Expr::Unary {
                op,
                expr: Box::new(right),
            });
        }

        self.parse_call_or_member()
    }

    fn parse_call_or_member(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.match_token(&[Token::OpenParen]) {
                // It is a function call or library function call
                let mut args = Vec::new();
                if !self.check(&Token::CloseParen) {
                    loop {
                        args.push(self.parse_expr()?);
                        if !self.match_token(&[Token::Comma]) {
                            break;
                        }
                    }
                }
                self.consume(&Token::CloseParen, "Expect ')' after function arguments")?;

                match expr {
                    Expr::Identifier(name) => {
                        expr = Expr::Call { callee: name, args };
                    }
                    _ => {
                        return Err("Can only call functions directly by name in Pascalelang".to_string());
                    }
                }
            } else if self.match_token(&[Token::Dot]) {
                // Member access - specifically library functions like `abou_chedid.mutlaq`
                let member_tok = self.advance().clone();
                let member_name = match member_tok {
                    Token::Identifier(s) => s,
                    _ => return Err("Expect library function name after '.'".to_string()),
                };

                // Let's check if the base expression is a library name
                match expr {
                    Expr::Identifier(lib_name) => {
                        // Lookahead: we expect `OpenParen` next to make it a library call
                        self.consume(&Token::OpenParen, "Expect '(' after library function reference")?;
                        let mut args = Vec::new();
                        if !self.check(&Token::CloseParen) {
                            loop {
                                args.push(self.parse_expr()?);
                                if !self.match_token(&[Token::Comma]) {
                                    break;
                                }
                            }
                        }
                        self.consume(&Token::CloseParen, "Expect ')' after library function arguments")?;
                        expr = Expr::LibCall {
                            lib: lib_name,
                            func: member_name,
                            args,
                        };
                    }
                    _ => {
                        return Err("Member access is only supported for standard library modules (e.g. abou_chedid.mutlaq)".to_string());
                    }
                }
            } else if self.match_token(&[Token::OpenBracket]) {
                let index_expr = self.parse_expr()?;
                self.consume(&Token::CloseBracket, "Expect ']' after index expression")?;
                expr = Expr::Index {
                    base: Box::new(expr),
                    index: Box::new(index_expr),
                };
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        if self.match_token(&[Token::Akid]) {
            return Ok(Expr::Literal(Literal::Bool(true)));
        }
        if self.match_token(&[Token::Kizb]) {
            return Ok(Expr::Literal(Literal::Bool(false)));
        }
        if self.match_token(&[Token::Fadi]) {
            return Ok(Expr::Literal(Literal::Null));
        }

        let tok = self.advance().clone();
        match tok {
            Token::Int(val) => Ok(Expr::Literal(Literal::Int(val))),
            Token::Float(val) => Ok(Expr::Literal(Literal::Float(val))),
            Token::StringVal(val) => Ok(Expr::Literal(Literal::String(val))),
            Token::Identifier(name) => Ok(Expr::Identifier(name)),
            Token::DaqetGalbi => Ok(Expr::Identifier("daqet_galbi".to_string())),
            Token::HobbiMeshHaky => Ok(Expr::Identifier("hobbi_mesh_haky".to_string())),
            Token::Sarkha => Ok(Expr::Identifier("sarkha".to_string())),
            Token::OpenParen => {
                let expr = self.parse_expr()?;
                self.consume(&Token::CloseParen, "Expect ')' after grouping expression")?;
                Ok(expr)
            }
            Token::OpenBracket => {
                // Array literal parsing
                let mut elements = Vec::new();
                if !self.check(&Token::CloseBracket) {
                    loop {
                        elements.push(self.parse_expr()?);
                        if !self.match_token(&[Token::Comma]) {
                            break;
                        }
                    }
                }
                self.consume(&Token::CloseBracket, "Expect ']' to close array literal")?;
                Ok(Expr::Array(elements))
            }
            _ => {
                let info = &self.tokens[self.current - 1];
                Err(format!(
                    "Expect expression at line {}, column {}. Found token {:?}",
                    info.pos.line, info.pos.column, info.token
                ))
            }
        }
    }
}
