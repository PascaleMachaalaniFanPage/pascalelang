use crate::ast::{Expr, Literal, Op, Stmt, UnaryOp};

thread_local! {
    static ACTIVE_EXCEPTIONS: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
}

pub trait CodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String>;
}

// ----------------------------------------------------
// PYTHON CODE GENERATOR
// ----------------------------------------------------
pub struct PythonCodeGen;

impl PythonCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{}= {}\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{}= {}\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let py_name = if name == "sahar_sahar" { "main" } else { name };
                let mut res = format!("{}def {}({}):\n", ind, py_name, params.join(", "));
                if body.is_empty() {
                    res.push_str(&format!("{}    pass\n", ind));
                } else {
                    for s in body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {}\n", ind, val_str))
                } else {
                    Ok(format!("{}return\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if {}:\n", ind, cond_str);
                if then_branch.is_empty() {
                    res.push_str(&format!("{}    pass\n", ind));
                } else {
                    for s in then_branch {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!("{}elif {}:\n", ind, elif_cond_str));
                    if elif_body.is_empty() {
                        res.push_str(&format!("{}    pass\n", ind));
                    } else {
                        for s in elif_body {
                            res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                        }
                    }
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(&format!("{}else:\n", ind));
                    if else_stmt.is_empty() {
                        res.push_str(&format!("{}    pass\n", ind));
                    } else {
                        for s in else_stmt {
                            res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                        }
                    }
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while {}:\n", ind, cond_str);
                if body.is_empty() {
                    res.push_str(&format!("{}    pass\n", ind));
                } else {
                    for s in body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break\n", ind)),
            Stmt::Continue => Ok(format!("{}continue\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try:\n", ind);
                if try_body.is_empty() {
                    res.push_str(&format!("{}    pass\n", ind));
                } else {
                    for s in try_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }
                res.push_str(&format!("{}except Exception as {}:\n", ind, err_name));
                if catch_body.is_empty() {
                    res.push_str(&format!("{}    pass\n", ind));
                } else {
                    for s in catch_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{}\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(if *b { "True" } else { "False" }.to_string()),
                Literal::Null => Ok("None".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print".to_string())
                } else if name == "hobbi_mesh_haky" {
                    // Python assert statement doesn't evaluate inside expressions natively unless wrapped.
                    // But in Pascalelang, they are usually called as statements.
                    // We will return a lambda or helper.
                    Ok("(lambda cond: (None if cond else exec('raise AssertionError(\"Love is not just talk!\")')))".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                // In Python, assignment inside expressions is done with walrus :=
                Ok(format!("({} := {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                if matches!(op, Op::Add) {
                    Ok(format!("_add({}, {})", left_str, right_str))
                } else {
                    let op_str = match op {
                        Op::Add => unreachable!(),
                        Op::Sub => "-",
                        Op::Mul => "*",
                        Op::Div => "/",
                        Op::Eq => "==",
                        Op::Neq => "!=",
                        Op::Lt => "<",
                        Op::Gt => ">",
                        Op::Lte => "<=",
                        Op::Gte => ">=",
                        Op::And => "and",
                        Op::Or => "or",
                    };
                    Ok(format!("({} {} {})", left_str, op_str, right_str))
                }
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "not ",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                let py_callee = if callee == "daqet_galbi" {
                    "print"
                } else if callee == "hobbi_mesh_haky" {
                    // Assertion check
                    return Ok(format!("assert {}", arg_strs.join(", ")));
                } else if callee == "sarkha" {
                    return Ok(format!("raise Exception({})", arg_strs.join(", ")));
                } else {
                    callee
                };
                Ok(format!("{}({})", py_callee, arg_strs.join(", ")))
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("abs({})", arg_strs.join(", "))),
                        "sada" => Ok(format!("round({})", arg_strs.join(", "))),
                        "irtijali" => Ok("random.random()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("{}.split({})", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("\"\".join({})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("{}[{}]", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[{}]", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for PythonCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("# Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani\n");
        header.push_str("import random\n\n");
        header.push_str("def _add(a, b):\n");
        header.push_str("    if isinstance(a, str) or isinstance(b, str):\n");
        header.push_str("        return str(a) + str(b)\n");
        header.push_str("    if isinstance(a, list) and isinstance(b, list):\n");
        header.push_str("        return a + b\n");
        header.push_str("    return a + b\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("\nif __name__ == '__main__':\n    main()\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// JAVASCRIPT CODE GENERATOR
// ----------------------------------------------------
pub struct JavaScriptCodeGen;

impl JavaScriptCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, is_const, val } => {
                let val_str = self.gen_expr(val)?;
                let keyword = if *is_const { "const" } else { "let" };
                Ok(format!("{}{} {} = {};\n", ind, keyword, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let js_name = if name == "sahar_sahar" { "main" } else { name };
                let mut res = format!("{}function {}({}) {{\n", ind, js_name, params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if ({}) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if ({}) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while ({}) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch ({}) {{\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("console.log".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let op_str = match op {
                    Op::Add => "+",
                    Op::Sub => "-",
                    Op::Mul => "*",
                    Op::Div => "/",
                    Op::Eq => "===",
                    Op::Neq => "!==",
                    Op::Lt => "<",
                    Op::Gt => ">",
                    Op::Lte => "<=",
                    Op::Gte => ">=",
                    Op::And => "&&",
                    Op::Or => "||",
                };
                Ok(format!("({} {} {})", left_str, op_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "!",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("console.log({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "((cond) => {{ if (!cond) throw new Error(\"Assertion failed: Love is not just talk!\"); }})({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("(() => {{ throw new Error({}) }})()", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("Math.abs({})", arg_strs.join(", "))),
                        "sada" => Ok(format!("Math.round({})", arg_strs.join(", "))),
                        "irtijali" => Ok("Math.random()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("{}.length", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("{}.split({})", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("{}.join(\"\")", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("{}[{}]", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[{}]", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for JavaScriptCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("\nmain();\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// GO CODE GENERATOR
// ----------------------------------------------------
pub struct GoCodeGen;

impl GoCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}var {} interface{{}} = {}\n{}_ = {}\n", ind, name, val_str, ind, name))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {}\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let go_name = if name == "sahar_sahar" {
                    "main".to_string()
                } else {
                    // Capitalize first letter to make it package-public, or keep lower. We will keep lower but sahar_sahar becomes main.
                    name.clone()
                };

                // Type declarations in Go: to keep transpiler simple we type params as interface{}
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("{} interface{{}}", p));
                }

                let mut res = format!("{}func {}({}) {{\n", ind, go_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {}\n", ind, val_str))
                } else {
                    Ok(format!("{}return\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if toBool({}) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if toBool({}) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}for toBool({}) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break\n", ind)),
            Stmt::Continue => Ok(format!("{}continue\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                // Try-catch in Go using defer-recover inside an anonymous IIFE
                let mut res = format!("{}func() {{\n", ind);
                res.push_str(&format!("{}    defer func() {{\n", ind));
                res.push_str(&format!("{}        if r := recover(); r != nil {{\n", ind));
                res.push_str(&format!("{}            {} := r\n", ind, err_name));
                res.push_str(&format!("{}            _ = {}\n", ind, err_name)); // avoid unused var compiler error
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 3)?);
                }
                res.push_str(&format!("{}        }}\n", ind));
                res.push_str(&format!("{}    }}()\n", ind));
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}()\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{}\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("nil".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("fmt.Println".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                // Go doesn't support assignment as expressions easily (no inline assignment except inside if init)
                // We wrap it in a helper function or assume clean structures. Let's just output the inline.
                Ok(format!("func() interface{{}} {{ {} = {}; return {} }}()", name, val_str, name))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "!",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("fmt.Println({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "func(cond bool) {{ if !cond {{ panic(\"Assertion failed: Love is not just talk!\") }} }}({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("panic({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    let s = self.gen_expr(arg)?;
                    arg_strs.push(s);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("math.Abs(toFloat({}))", arg_strs.join(", "))),
                        "sada" => Ok(format!("math.Round(toFloat({}))", arg_strs.join(", "))),
                        "irtijali" => Ok("rand.Float64()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("strings.Split(fmt.Sprint({}), fmt.Sprint({}))", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("strings.Join(toSliceOfString({}), \"\")", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("_index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[]interface{{}}{{{}}}", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for GoCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani\n");
        header.push_str("package main\n\n");
        header.push_str("import (\n");
        header.push_str("    \"fmt\"\n");
        header.push_str("    \"math\"\n");
        header.push_str("    \"math/rand\"\n");
        header.push_str("    \"strings\"\n");
        header.push_str(")\n\n");

        // Helper to silence unused library warnings
        header.push_str("var _ = fmt.Println\n");
        header.push_str("var _ = math.Abs\n");
        header.push_str("var _ = rand.Float64\n");
        header.push_str("var _ = strings.Split\n\n");

        // Helper functions for dynamic typing in Go
        header.push_str("func toFloat(v interface{}) float64 {\n");
        header.push_str("    switch val := v.(type) {\n");
        header.push_str("    case int: return float64(val)\n");
        header.push_str("    case int64: return float64(val)\n");
        header.push_str("    case float64: return val\n");
        header.push_str("    }\n");
        header.push_str("    return 0.0\n");
        header.push_str("}\n\n");

        header.push_str("func toBool(v interface{}) bool {\n");
        header.push_str("    if b, ok := v.(bool); ok { return b }\n");
        header.push_str("    return v != nil\n");
        header.push_str("}\n\n");

        header.push_str("func _index(base, idx interface{}) interface{} {\n");
        header.push_str("    i := int(toFloat(idx))\n");
        header.push_str("    switch arr := base.(type) {\n");
        header.push_str("    case []interface{}: return arr[i]\n");
        header.push_str("    case []string: return arr[i]\n");
        header.push_str("    case []float64: return arr[i]\n");
        header.push_str("    case []int: return arr[i]\n");
        header.push_str("    case string: return string(arr[i])\n");
        header.push_str("    }\n");
        header.push_str("    return nil\n");
        header.push_str("}\n\n");

        header.push_str("func _len(v interface{}) int {\n");
        header.push_str("    if s, ok := v.(string); ok { return len(s) }\n");
        header.push_str("    if arr, ok := v.([]interface{}); ok { return len(arr) }\n");
        header.push_str("    if arr, ok := v.([]string); ok { return len(arr) }\n");
        header.push_str("    return 0\n");
        header.push_str("}\n\n");

        header.push_str("func toSliceOfString(v interface{}) []string {\n");
        header.push_str("    if arr, ok := v.([]string); ok { return arr }\n");
        header.push_str("    if arr, ok := v.([]interface{}); ok {\n");
        header.push_str("        res := make([]string, len(arr))\n");
        header.push_str("        for i, val := range arr { res[i] = fmt.Sprint(val) }\n");
        header.push_str("        return res\n");
        header.push_str("    }\n");
        header.push_str("    return []string{fmt.Sprint(v)}\n");
        header.push_str("}\n\n");

        header.push_str("func _add(a, b interface{}) interface{} {\n");
        header.push_str("    if a == nil && b == nil { return nil }\n");
        header.push_str("    if s1, ok1 := a.(string); ok1 {\n");
        header.push_str("        return s1 + fmt.Sprint(b)\n");
        header.push_str("    }\n");
        header.push_str("    if s2, ok2 := b.(string); ok2 {\n");
        header.push_str("        return fmt.Sprint(a) + s2\n");
        header.push_str("    }\n");
        header.push_str("    return toFloat(a) + toFloat(b)\n");
        header.push_str("}\n\n");

        header.push_str("func _sub(a, b interface{}) interface{} { return toFloat(a) - toFloat(b) }\n");
        header.push_str("func _mul(a, b interface{}) interface{} { return toFloat(a) * toFloat(b) }\n");
        header.push_str("func _div(a, b interface{}) interface{} { return toFloat(a) / toFloat(b) }\n\n");

        header.push_str("func _eq(a, b interface{}) bool {\n");
        header.push_str("    if a == nil || b == nil { return a == b }\n");
        header.push_str("    if s1, ok1 := a.(string); ok1 { return s1 == fmt.Sprint(b) }\n");
        header.push_str("    if s2, ok2 := b.(string); ok2 { return fmt.Sprint(a) == s2 }\n");
        header.push_str("    return toFloat(a) == toFloat(b)\n");
        header.push_str("}\n\n");

        header.push_str("func _neq(a, b interface{}) bool { return !_eq(a, b) }\n");
        header.push_str("func _lt(a, b interface{}) bool { return toFloat(a) < toFloat(b) }\n");
        header.push_str("func _gt(a, b interface{}) bool { return toFloat(a) > toFloat(b) }\n");
        header.push_str("func _lte(a, b interface{}) bool { return toFloat(a) <= toFloat(b) }\n");
        header.push_str("func _gte(a, b interface{}) bool { return toFloat(a) >= toFloat(b) }\n\n");

        header.push_str("func _and(a, b interface{}) bool { return toBool(a) && toBool(b) }\n");
        header.push_str("func _or(a, b interface{}) bool { return toBool(a) || toBool(b) }\n\n");

        let mut body = String::new();
        for stmt in ast {
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// C++ CODE GENERATOR
// ----------------------------------------------------
pub struct CppCodeGen;

impl CppCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, is_const, val } => {
                let val_str = self.gen_expr(val)?;
                let prefix = if *is_const { "const std::any " } else { "std::any " };
                Ok(format!("{}{}{} = {};\n", ind, prefix, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let cpp_name = if name == "sahar_sahar" {
                    "main".to_string()
                } else {
                    name.clone()
                };

                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("std::any {}", p));
                }

                let ret_type = if cpp_name == "main" { "int" } else { "std::any" };

                let mut res = format!("{}{} {}({}) {{\n", ind, ret_type, cpp_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }

                if cpp_name == "main" {
                    res.push_str(&format!("{}    return 0;\n", ind));
                } else {
                    res.push_str(&format!("{}    return std::any();\n", ind));
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if (toBool({})) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if (toBool({})) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while (toBool({})) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch (const std::exception& {}) {{\n", ind, err_name));
                
                // Track exception variable name
                ACTIVE_EXCEPTIONS.with(|l| l.borrow_mut().push(err_name.clone()));
                
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                
                // Untrack
                ACTIVE_EXCEPTIONS.with(|l| l.borrow_mut().pop());
                
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("std::string(\"{}\")", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("nullptr".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print_var".to_string())
                } else {
                    let is_exception = ACTIVE_EXCEPTIONS.with(|l| l.borrow().contains(name));
                    if is_exception {
                        Ok(format!("std::string({}.what())", name))
                    } else {
                        Ok(name.clone())
                    }
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "!",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("print_var({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "[](bool cond) {{ if (!cond) throw std::runtime_error(\"Assertion failed: Love is not just talk!\"); }}({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("throw std::runtime_error({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("std::abs(toDouble({}))", arg_strs.join(", "))),
                        "sada" => Ok(format!("std::round(toDouble({}))", arg_strs.join(", "))),
                        "irtijali" => Ok("std::any([]() { std::random_device rd; std::mt19937 gen(rd()); std::uniform_real_distribution<> dis(0.0, 1.0); return dis(gen); })()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("split_string_any({}, {})", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("join_strings_any({})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("_index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                // In C++ we can transpile to a std::vector of a custom dynamic object or std::any.
                // We'll output std::vector<std::any>.
                Ok(format!("std::vector<std::any>{{{}}}", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for CppCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani\n");
        header.push_str("#include <iostream>\n");
        header.push_str("#include <string>\n");
        header.push_str("#include <cmath>\n");
        header.push_str("#include <vector>\n");
        header.push_str("#include <stdexcept>\n");
        header.push_str("#include <random>\n");
        header.push_str("#include <any>\n");
        header.push_str("#include <sstream>\n\n");

        // Helper printing functions & C++ helper functions for dynamic type emulation (std::any)
        header.push_str("inline double toDouble(const std::any& a) {\n");
        header.push_str("    if (!a.has_value()) return 0.0;\n");
        header.push_str("    if (a.type() == typeid(int)) return std::any_cast<int>(a);\n");
        header.push_str("    if (a.type() == typeid(double)) return std::any_cast<double>(a);\n");
        header.push_str("    if (a.type() == typeid(float)) return std::any_cast<float>(a);\n");
        header.push_str("    if (a.type() == typeid(long long)) return std::any_cast<long long>(a);\n");
        header.push_str("    return 0.0;\n");
        header.push_str("}\n\n");

        header.push_str("inline bool toBool(const std::any& a) {\n");
        header.push_str("    if (!a.has_value()) return false;\n");
        header.push_str("    if (a.type() == typeid(bool)) return std::any_cast<bool>(a);\n");
        header.push_str("    if (a.type() == typeid(int)) return std::any_cast<int>(a) != 0;\n");
        header.push_str("    return true;\n");
        header.push_str("}\n\n");

        header.push_str("inline std::string toString(const std::any& a) {\n");
        header.push_str("    if (!a.has_value()) return \"fadi\";\n");
        header.push_str("    if (a.type() == typeid(std::string)) return std::any_cast<std::string>(a);\n");
        header.push_str("    if (a.type() == typeid(const char*)) return std::string(std::any_cast<const char*>(a));\n");
        header.push_str("    if (a.type() == typeid(int)) return std::to_string(std::any_cast<int>(a));\n");
        header.push_str("    if (a.type() == typeid(double)) {\n");
        header.push_str("        std::ostringstream ss;\n");
        header.push_str("        ss << std::any_cast<double>(a);\n");
        header.push_str("        return ss.str();\n");
        header.push_str("    }\n");
        header.push_str("    if (a.type() == typeid(float)) {\n");
        header.push_str("        std::ostringstream ss;\n");
        header.push_str("        ss << std::any_cast<float>(a);\n");
        header.push_str("        return ss.str();\n");
        header.push_str("    }\n");
        header.push_str("    if (a.type() == typeid(long long)) return std::to_string(std::any_cast<long long>(a));\n");
        header.push_str("    if (a.type() == typeid(bool)) return std::any_cast<bool>(a) ? \"akid\" : \"kizb\";\n");
        header.push_str("    return \"[any]\";\n");
        header.push_str("}\n\n");

        header.push_str("template<typename T>\nvoid print_var(const T& val) {\n    std::cout << val << std::endl;\n}\n\n");
        header.push_str("inline void print_var(const std::any& val) {\n    std::cout << toString(val) << std::endl;\n}\n\n");
        header.push_str("inline void print_var(const std::vector<std::any>& vec) {\n    std::cout << \"[Array]\" << std::endl;\n}\n\n");

        // Helper string split function
        header.push_str("inline std::vector<std::string> split_string(const std::string& s, const std::string& delimiter) {\n");
        header.push_str("    std::vector<std::string> tokens;\n");
        header.push_str("    size_t prev = 0, pos = 0;\n");
        header.push_str("    while ((pos = s.find(delimiter, prev)) != std::string::npos) {\n");
        header.push_str("        tokens.push_back(s.substr(prev, pos - prev));\n");
        header.push_str("        prev = pos + delimiter.length();\n");
        header.push_str("    }\n");
        header.push_str("    tokens.push_back(s.substr(prev));\n");
        header.push_str("    return tokens;\n");
        header.push_str("}\n\n");

        header.push_str("inline std::vector<std::any> split_string_any(const std::any& s, const std::any& delimiter) {\n");
        header.push_str("    std::vector<std::string> parts = split_string(toString(s), toString(delimiter));\n");
        header.push_str("    std::vector<std::any> res;\n");
        header.push_str("    for (const auto& p : parts) res.push_back(std::any(p));\n");
        header.push_str("    return res;\n");
        header.push_str("}\n\n");

        header.push_str("inline std::any _index(const std::any& base, const std::any& idx) {\n");
        header.push_str("    int i = static_cast<int>(toDouble(idx));\n");
        header.push_str("    if (base.type() == typeid(std::vector<std::any>)) {\n");
        header.push_str("        return std::any_cast<std::vector<std::any>>(base)[i];\n");
        header.push_str("    }\n");
        header.push_str("    if (base.type() == typeid(std::string)) {\n");
        header.push_str("        return std::string(1, std::any_cast<std::string>(base)[i]);\n");
        header.push_str("    }\n");
        header.push_str("    return std::any();\n");
        header.push_str("}\n\n");

        header.push_str("inline int _len(const std::any& a) {\n");
        header.push_str("    if (!a.has_value()) return 0;\n");
        header.push_str("    if (a.type() == typeid(std::string)) return std::any_cast<std::string>(a).length();\n");
        header.push_str("    if (a.type() == typeid(std::vector<std::any>)) return std::any_cast<std::vector<std::any>>(a).size();\n");
        header.push_str("    return 0;\n");
        header.push_str("}\n\n");

        // Helper string join function
        header.push_str("inline std::string join_strings(const std::vector<std::string>& vec) {\n");
        header.push_str("    std::ostringstream imploded;\n");
        header.push_str("    for (const auto& s : vec) imploded << s;\n");
        header.push_str("    return imploded.str();\n");
        header.push_str("}\n\n");

        header.push_str("inline std::string join_strings_any(const std::any& vec) {\n");
        header.push_str("    if (vec.type() == typeid(std::vector<std::any>)) {\n");
        header.push_str("        std::ostringstream imploded;\n");
        header.push_str("        for (const auto& item : std::any_cast<std::vector<std::any>>(vec)) {\n");
        header.push_str("            imploded << toString(item);\n");
        header.push_str("        }\n");
        header.push_str("        return imploded.str();\n");
        header.push_str("    }\n");
        header.push_str("    return toString(vec);\n");
        header.push_str("}\n\n");

        // Operators
        header.push_str("inline std::any _add(const std::any& a, const std::any& b) {\n");
        header.push_str("    if (a.type() == typeid(std::string) || b.type() == typeid(std::string) ||\n");
        header.push_str("        a.type() == typeid(const char*) || b.type() == typeid(const char*)) {\n");
        header.push_str("        return toString(a) + toString(b);\n");
        header.push_str("    }\n");
        header.push_str("    return toDouble(a) + toDouble(b);\n");
        header.push_str("}\n\n");

        header.push_str("inline std::any _sub(const std::any& a, const std::any& b) { return toDouble(a) - toDouble(b); }\n");
        header.push_str("inline std::any _mul(const std::any& a, const std::any& b) { return toDouble(a) * toDouble(b); }\n");
        header.push_str("inline std::any _div(const std::any& a, const std::any& b) { return toDouble(a) / toDouble(b); }\n\n");

        header.push_str("inline bool _eq(const std::any& a, const std::any& b) {\n");
        header.push_str("    if (a.type() == typeid(std::string) || b.type() == typeid(std::string)) {\n");
        header.push_str("        return toString(a) == toString(b);\n");
        header.push_str("    }\n");
        header.push_str("    return toDouble(a) == toDouble(b);\n");
        header.push_str("}\n\n");

        header.push_str("inline bool _neq(const std::any& a, const std::any& b) { return !_eq(a, b); }\n");
        header.push_str("inline bool _lt(const std::any& a, const std::any& b) { return toDouble(a) < toDouble(b); }\n");
        header.push_str("inline bool _gt(const std::any& a, const std::any& b) { return toDouble(a) > toDouble(b); }\n");
        header.push_str("inline bool _lte(const std::any& a, const std::any& b) { return toDouble(a) <= toDouble(b); }\n");
        header.push_str("inline bool _gte(const std::any& a, const std::any& b) { return toDouble(a) >= toDouble(b); }\n\n");

        header.push_str("inline bool _and(const std::any& a, const std::any& b) { return toBool(a) && toBool(b); }\n");
        header.push_str("inline bool _or(const std::any& a, const std::any& b) { return toBool(a) || toBool(b); }\n\n");

        let mut body = String::new();
        for stmt in ast {
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// TYPESCRIPT CODE GENERATOR
// ----------------------------------------------------
pub struct TypeScriptCodeGen;

impl TypeScriptCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, is_const, val } => {
                let val_str = self.gen_expr(val)?;
                let keyword = if *is_const { "const" } else { "let" };
                Ok(format!("{}{} {}: any = {};\n", ind, keyword, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let ts_name = if name == "sahar_sahar" { "main" } else { name };
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("{}: any", p));
                }
                let mut res = format!("{}function {}({}): any {{\n", ind, ts_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if ({}) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if ({}) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while ({}) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch ({}) {{\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("console.log".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let op_str = match op {
                    Op::Add => "+",
                    Op::Sub => "-",
                    Op::Mul => "*",
                    Op::Div => "/",
                    Op::Eq => "===",
                    Op::Neq => "!==",
                    Op::Lt => "<",
                    Op::Gt => ">",
                    Op::Lte => "<=",
                    Op::Gte => ">=",
                    Op::And => "&&",
                    Op::Or => "||",
                };
                Ok(format!("({} {} {})", left_str, op_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "!",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("console.log({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "((cond: any) => {{ if (!cond) throw new Error(\"Assertion failed: Love is not just talk!\"); }})({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("(() => {{ throw new Error({}) }})()", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("Math.abs({})", arg_strs.join(", "))),
                        "sada" => Ok(format!("Math.round({})", arg_strs.join(", "))),
                        "irtijali" => Ok("Math.random()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("{}.length", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("{}.split({})", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("{}.join(\"\")", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("{}[{}]", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[{}]", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for TypeScriptCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (TypeScript Target)\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("\nmain();\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// PHP CODE GENERATOR
// ----------------------------------------------------
pub struct PhpCodeGen;

impl PhpCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}${} = {};\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}${} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let php_name = if name == "sahar_sahar" { "main" } else { name };
                let mut prepended_params = Vec::new();
                for p in params {
                    prepended_params.push(format!("${}", p));
                }
                let mut res = format!("{}function {}({}) {{\n", ind, php_name, prepended_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if (toBool({})) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if (toBool({})) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while (toBool({})) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch (Throwable ${}) {{\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\"").replace("$", "\\$"))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print_var".to_string())
                } else {
                    Ok(format!("${}", name))
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("(${} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "!",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("print_var({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "(function($cond) {{ if (!$cond) throw new Exception(\"Assertion failed: Love is not just talk!\"); }})({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("(function($msg) {{ throw new Exception($msg); }})({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("abs({})", arg_strs.join(", "))),
                        "sada" => Ok(format!("round({})", arg_strs.join(", "))),
                        "irtijali" => Ok("(mt_rand() / mt_getrandmax())".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("explode({}, {})", arg_strs[1], arg_strs[0]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("implode(\"\", {})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("_index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[{}]", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for PhpCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("<?php\n");
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (PHP Target)\n\n");

        header.push_str("function toBool($v) {\n");
        header.push_str("    if (is_bool($v)) return $v;\n");
        header.push_str("    if ($v === null || $v === 'fadi') return false;\n");
        header.push_str("    if ($v === 'kizb') return false;\n");
        header.push_str("    if ($v === 'akid') return true;\n");
        header.push_str("    return (bool)$v;\n");
        header.push_str("}\n\n");

        header.push_str("function toString($v) {\n");
        header.push_str("    if ($v === null || $v === 'fadi') return 'fadi';\n");
        header.push_str("    if ($v === true || $v === 'akid') return 'akid';\n");
        header.push_str("    if ($v === false || $v === 'kizb') return 'kizb';\n");
        header.push_str("    if (is_array($v)) return '[Array]';\n");
        header.push_str("    return (string)$v;\n");
        header.push_str("}\n\n");

        header.push_str("function print_var($v) {\n");
        header.push_str("    echo toString($v) . \"\\n\";\n");
        header.push_str("}\n\n");

        header.push_str("function _add($a, $b) {\n");
        header.push_str("    if (is_string($a) || is_string($b)) {\n");
        header.push_str("        return toString($a) . toString($b);\n");
        header.push_str("    }\n");
        header.push_str("    if (is_array($a) && is_array($b)) {\n");
        header.push_str("        return array_merge($a, $b);\n");
        header.push_str("    }\n");
        header.push_str("    return $a + $b;\n");
        header.push_str("}\n\n");

        header.push_str("function _sub($a, $b) { return $a - $b; }\n");
        header.push_str("function _mul($a, $b) { return $a * $b; }\n");
        header.push_str("function _div($a, $b) { return $a / $b; }\n\n");

        header.push_str("function _eq($a, $b) {\n");
        header.push_str("    return toString($a) === toString($b);\n");
        header.push_str("}\n\n");

        header.push_str("function _neq($a, $b) { return !_eq($a, $b); }\n");
        header.push_str("function _lt($a, $b) { return $a < $b; }\n");
        header.push_str("function _gt($a, $b) { return $a > $b; }\n");
        header.push_str("function _lte($a, $b) { return $a <= $b; }\n");
        header.push_str("function _gte($a, $b) { return $a >= $b; }\n");
        header.push_str("function _and($a, $b) { return toBool($a) && toBool($b); }\n");
        header.push_str("function _or($a, $b) { return toBool($a) || toBool($b); }\n\n");

        header.push_str("function _index($base, $idx) {\n");
        header.push_str("    if (is_string($base)) {\n");
        header.push_str("        return $base[(int)$idx];\n");
        header.push_str("    }\n");
        header.push_str("    return $base[$idx];\n");
        header.push_str("}\n\n");

        header.push_str("function _len($base) {\n");
        header.push_str("    if (is_string($base)) return strlen($base);\n");
        header.push_str("    if (is_array($base)) return count($base);\n");
        header.push_str("    return 0;\n");
        header.push_str("}\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("\nmain();\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// JAVA CODE GENERATOR
// ----------------------------------------------------
pub struct JavaCodeGen;

impl JavaCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}Object {} = {};\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let java_name = if name == "sahar_sahar" { "sahar_sahar" } else { name };
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("Object {}", p));
                }
                let mut res = format!("{}public static Object {}({}) {{\n", ind, java_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}    return null;\n", ind));
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return null;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if (toBool({})) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if (toBool({})) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while (toBool({})) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch (Exception {}) {{\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print_var".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                match op {
                    UnaryOp::Not => Ok(format!("(!toBool({}))", expr_str)),
                    UnaryOp::Neg => Ok(format!("(-toDouble({}))", expr_str)),
                }
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("print_var({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "new Object() {{ Object check(Object cond) {{ if (!temp_compiled.toBool(cond)) throw new RuntimeException(\"Assertion failed: Love is not just talk!\"); return null; }} }}.check({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("new Object() {{ void throwErr(Object msg) {{ throw new RuntimeException(temp_compiled.toString(msg)); }} }}.throwErr({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("Math.abs(toDouble({}))", arg_strs.join(", "))),
                        "sada" => Ok(format!("Math.round(toDouble({}))", arg_strs.join(", "))),
                        "irtijali" => Ok("Math.random()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("new ArrayList<Object>(Arrays.asList(toString({}).split(java.util.regex.Pattern.quote(toString({})))))", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("_damj({})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("_index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("new ArrayList<Object>(Arrays.asList(new Object[]{{{}}}))", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for JavaCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (Java Target)\n");
        header.push_str("import java.util.*;\n\n");
        header.push_str("public class temp_compiled {\n");

        // Helpers
        header.push_str("    public static double toDouble(Object o) {\n");
        header.push_str("        if (o == null) return 0.0;\n");
        header.push_str("        if (o instanceof Number) return ((Number) o).doubleValue();\n");
        header.push_str("        if (o instanceof String) {\n");
        header.push_str("            try { return Double.parseDouble((String) o); } catch (Exception e) { return 0.0; }\n");
        header.push_str("        }\n");
        header.push_str("        if (o instanceof Boolean) return (Boolean) o ? 1.0 : 0.0;\n");
        header.push_str("        return 0.0;\n");
        header.push_str("    }\n\n");

        header.push_str("    public static boolean toBool(Object o) {\n");
        header.push_str("        if (o == null) return false;\n");
        header.push_str("        if (o instanceof Boolean) return (Boolean) o;\n");
        header.push_str("        if (o instanceof Number) return ((Number) o).doubleValue() != 0.0;\n");
        header.push_str("        if (o instanceof String) return !((String) o).isEmpty() && !((String) o).equals(\"kizb\");\n");
        header.push_str("        return true;\n");
        header.push_str("    }\n\n");

        header.push_str("    public static String toString(Object o) {\n");
        header.push_str("        if (o == null) return \"fadi\";\n");
        header.push_str("        if (o instanceof Boolean) return (Boolean) o ? \"akid\" : \"kizb\";\n");
        header.push_str("        if (o instanceof Double) {\n");
        header.push_str("            double d = (Double) o;\n");
        header.push_str("            if (d == (long) d) return String.valueOf((long) d);\n");
        header.push_str("            return String.valueOf(d);\n");
        header.push_str("        }\n");
        header.push_str("        return String.valueOf(o);\n");
        header.push_str("    }\n\n");

        header.push_str("    public static void print_var(Object o) {\n");
        header.push_str("        System.out.println(toString(o));\n");
        header.push_str("    }\n\n");

        header.push_str("    public static Object _add(Object a, Object b) {\n");
        header.push_str("        if (a instanceof String || b instanceof String) return toString(a) + toString(b);\n");
        header.push_str("        if (a instanceof List && b instanceof List) {\n");
        header.push_str("            List<Object> res = new ArrayList<>((List) a);\n");
        header.push_str("            res.addAll((List) b);\n");
        header.push_str("            return res;\n");
        header.push_str("        }\n");
        header.push_str("        return toDouble(a) + toDouble(b);\n");
        header.push_str("    }\n\n");

        header.push_str("    public static Object _sub(Object a, Object b) { return toDouble(a) - toDouble(b); }\n");
        header.push_str("    public static Object _mul(Object a, Object b) { return toDouble(a) * toDouble(b); }\n");
        header.push_str("    public static Object _div(Object a, Object b) { return toDouble(a) / toDouble(b); }\n\n");

        header.push_str("    public static boolean _eq(Object a, Object b) {\n");
        header.push_str("        if (a == null || b == null) return a == b;\n");
        header.push_str("        if (a instanceof String || b instanceof String) return toString(a).equals(toString(b));\n");
        header.push_str("        return toDouble(a) == toDouble(b);\n");
        header.push_str("    }\n\n");

        header.push_str("    public static boolean _neq(Object a, Object b) { return !_eq(a, b); }\n");
        header.push_str("    public static boolean _lt(Object a, Object b) { return toDouble(a) < toDouble(b); }\n");
        header.push_str("    public static boolean _gt(Object a, Object b) { return toDouble(a) > toDouble(b); }\n");
        header.push_str("    public static boolean _lte(Object a, Object b) { return toDouble(a) <= toDouble(b); }\n");
        header.push_str("    public static boolean _gte(Object a, Object b) { return toDouble(a) >= toDouble(b); }\n");
        header.push_str("    public static boolean _and(Object a, Object b) { return toBool(a) && toBool(b); }\n");
        header.push_str("    public static boolean _or(Object a, Object b) { return toBool(a) || toBool(b); }\n\n");

        header.push_str("    public static Object _index(Object base, Object index) {\n");
        header.push_str("        int idx = (int) toDouble(index);\n");
        header.push_str("        if (base instanceof List) return ((List<?>) base).get(idx);\n");
        header.push_str("        if (base instanceof String) return String.valueOf(((String) base).charAt(idx));\n");
        header.push_str("        return null;\n");
        header.push_str("    }\n\n");

        header.push_str("    public static int _len(Object base) {\n");
        header.push_str("        if (base instanceof List) return ((List<?>) base).size();\n");
        header.push_str("        if (base instanceof String) return ((String) base).length();\n");
        header.push_str("        return 0;\n");
        header.push_str("    }\n\n");

        header.push_str("    public static String _damj(Object list) {\n");
        header.push_str("        if (list instanceof List) {\n");
        header.push_str("            StringBuilder sb = new StringBuilder();\n");
        header.push_str("            for (Object o : (List) list) sb.append(toString(o));\n");
        header.push_str("            return sb.toString();\n");
        header.push_str("        }\n");
        header.push_str("        return toString(list);\n");
        header.push_str("    }\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 1)?);
        }

        if has_main {
            body.push_str("    public static void main(String[] args) {\n");
            body.push_str("        try { sahar_sahar(); } catch (Exception e) { e.printStackTrace(); }\n");
            body.push_str("    }\n");
        }

        body.push_str("}\n");

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// RUBY CODE GENERATOR
// ----------------------------------------------------
pub struct RubyCodeGen;

impl RubyCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "  ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {}\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {}\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let rb_name = if name == "sahar_sahar" { "main" } else { name };
                let mut res = format!("{}def {}({})\n", ind, rb_name, params.join(", "));
                if body.is_empty() {
                    res.push_str(&format!("{}  nil\n", ind));
                } else {
                    for s in body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }
                res.push_str(&format!("{}end\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {}\n", ind, val_str))
                } else {
                    Ok(format!("{}return\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if _to_bool({})\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!("{}elsif _to_bool({})\n", ind, elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(&format!("{}else\n", ind));
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                }
                res.push_str(&format!("{}end\n", ind));
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while _to_bool({})\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}end\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break\n", ind)),
            Stmt::Continue => Ok(format!("{}next\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}begin\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}rescue => {}\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}end\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{}\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(if *b { "true" } else { "false" }.to_string()),
                Literal::Null => Ok("nil".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print_var".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                let op_str = match op {
                    UnaryOp::Not => "!",
                    UnaryOp::Neg => "-",
                };
                Ok(format!("({}{})", op_str, expr_str))
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("print_var({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "raise \"Assertion failed: Love is not just talk!\" unless _to_bool({})",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("raise StandardError.new({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("_to_float({}).abs", arg_strs.join(", "))),
                        "sada" => Ok(format!("_to_float({}).round", arg_strs.join(", "))),
                        "irtijali" => Ok("rand()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("_to_string({}).split(_to_string({}))", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("{}.join(\"\")", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("{}[_to_float({}).to_i]", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[{}]", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for RubyCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("# Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (Ruby Target)\n\n");

        header.push_str("def _to_float(v)\n");
        header.push_str("  return 0.0 if v.nil?\n");
        header.push_str("  return v.to_f if v.respond_to?(:to_f)\n");
        header.push_str("  0.0\n");
        header.push_str("end\n\n");

        header.push_str("def _to_bool(v)\n");
        header.push_str("  return false if v.nil?\n");
        header.push_str("  return v if v.is_a?(TrueClass) || v.is_a?(FalseClass)\n");
        header.push_str("  return v != 0 if v.is_a?(Numeric)\n");
        header.push_str("  return !v.empty? && v != \"kizb\" if v.is_a?(String)\n");
        header.push_str("  true\n");
        header.push_str("end\n\n");

        header.push_str("def _to_string(v)\n");
        header.push_str("  return \"fadi\" if v.nil?\n");
        header.push_str("  return \"akid\" if v == true\n");
        header.push_str("  return \"kizb\" if v == false\n");
        header.push_str("  if v.is_a?(Float)\n");
        header.push_str("    return v.to_i.to_s if v == v.to_i\n");
        header.push_str("  end\n");
        header.push_str("  v.to_s\n");
        header.push_str("end\n\n");

        header.push_str("def print_var(v)\n");
        header.push_str("  puts _to_string(v)\n");
        header.push_str("end\n\n");

        header.push_str("def _add(a, b)\n");
        header.push_str("  if a.is_a?(String) || b.is_a?(String)\n");
        header.push_str("    return _to_string(a) + _to_string(b)\n");
        header.push_str("  elsif a.is_a?(Array) && b.is_a?(Array)\n");
        header.push_str("    return a + b\n");
        header.push_str("  end\n");
        header.push_str("  _to_float(a) + _to_float(b)\n");
        header.push_str("end\n\n");

        header.push_str("def _sub(a, b); _to_float(a) - _to_float(b); end\n");
        header.push_str("def _mul(a, b); _to_float(a) * _to_float(b); end\n");
        header.push_str("def _div(a, b); _to_float(a) / _to_float(b); end\n\n");

        header.push_str("def _eq(a, b)\n");
        header.push_str("  if a.is_a?(String) || b.is_a?(String)\n");
        header.push_str("    return _to_string(a) == _to_string(b)\n");
        header.push_str("  end\n");
        header.push_str("  _to_float(a) == _to_float(b)\n");
        header.push_str("end\n\n");

        header.push_str("def _neq(a, b); !_eq(a, b); end\n");
        header.push_str("def _lt(a, b); _to_float(a) < _to_float(b); end\n");
        header.push_str("def _gt(a, b); _to_float(a) > _to_float(b); end\n");
        header.push_str("def _lte(a, b); _to_float(a) <= _to_float(b); end\n");
        header.push_str("def _gte(a, b); _to_float(a) >= _to_float(b); end\n");
        header.push_str("def _and(a, b); _to_bool(a) && _to_bool(b); end\n");
        header.push_str("def _or(a, b); _to_bool(a) || _to_bool(b); end\n\n");

        header.push_str("def _len(v)\n");
        header.push_str("  return v.length if v.is_a?(String) || v.is_a?(Array)\n");
        header.push_str("  0\n");
        header.push_str("end\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("\nmain\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// KOTLIN CODE GENERATOR
// ----------------------------------------------------
pub struct KotlinCodeGen;

impl KotlinCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}var {}: Any? = {}\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {}\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let kt_name = if name == "sahar_sahar" { "sahar_sahar" } else { name };
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("{}: Any?", p));
                }
                let mut res = format!("{}fun {}({}): Any? {{\n", ind, kt_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}    return null\n", ind));
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {}\n", ind, val_str))
                } else {
                    Ok(format!("{}return null\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if (toBool({})) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if (toBool({})) {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while (toBool({})) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break\n", ind)),
            Stmt::Continue => Ok(format!("{}continue\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch ({}: Exception) {{\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{}\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(i.to_string()),
                Literal::Float(f) => Ok(f.to_string()),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(b.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print_var".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                match op {
                    UnaryOp::Not => Ok(format!("(!toBool({}))", expr_str)),
                    UnaryOp::Neg => Ok(format!("(-toDouble({}))", expr_str)),
                }
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("print_var({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "run {{ if (!toBool({})) throw RuntimeException(\"Assertion failed: Love is not just talk!\") }}" ,
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("run {{ throw RuntimeException(toString({})) }}" , arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("Math.abs(toDouble({}))", arg_strs.join(", "))),
                        "sada" => Ok(format!("Math.round(toDouble({}))", arg_strs.join(", "))),
                        "irtijali" => Ok("Math.random()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("ArrayList(toString({}).split(toString({}).toRegex()))", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("_damj({})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("_index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("ArrayList(listOf({}))", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for KotlinCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (Kotlin Target)\n");
        header.push_str("import java.util.ArrayList\n\n");

        header.push_str("fun toDouble(o: Any?): Double {\n");
        header.push_str("    if (o == null) return 0.0\n");
        header.push_str("    if (o is Number) return o.toDouble()\n");
        header.push_str("    if (o is String) return o.toDoubleOrNull() ?: 0.0\n");
        header.push_str("    if (o is Boolean) return if (o) 1.0 else 0.0\n");
        header.push_str("    return 0.0\n");
        header.push_str("}\n\n");

        header.push_str("fun toBool(o: Any?): Boolean {\n");
        header.push_str("    if (o == null) return false\n");
        header.push_str("    if (o is Boolean) return o\n");
        header.push_str("    if (o is Number) return o.toDouble() != 0.0\n");
        header.push_str("    if (o is String) return o.isNotEmpty() && o != \"kizb\"\n");
        header.push_str("    return true\n");
        header.push_str("}\n\n");

        header.push_str("fun toString(o: Any?): String {\n");
        header.push_str("    if (o == null) return \"fadi\"\n");
        header.push_str("    if (o is Boolean) return if (o) \"akid\" else \"kizb\"\n");
        header.push_str("    if (o is Double) {\n");
        header.push_str("        if (o == o.toLong().toDouble()) return o.toLong().toString()\n");
        header.push_str("        return o.toString()\n");
        header.push_str("    }\n");
        header.push_str("    return o.toString()\n");
        header.push_str("}\n\n");

        header.push_str("fun print_var(o: Any?) {\n");
        header.push_str("    println(toString(o))\n");
        header.push_str("}\n\n");

        header.push_str("fun _add(a: Any?, b: Any?): Any? {\n");
        header.push_str("    if (a is String || b is String) return toString(a) + toString(b)\n");
        header.push_str("    if (a is ArrayList<*> && b is ArrayList<*>) {\n");
        header.push_str("        val res = ArrayList<Any?>()\n");
        header.push_str("        res.addAll(a as ArrayList<Any?>)\n");
        header.push_str("        res.addAll(b as ArrayList<Any?>)\n");
        header.push_str("        return res\n");
        header.push_str("    }\n");
        header.push_str("    return toDouble(a) + toDouble(b)\n");
        header.push_str("}\n\n");

        header.push_str("fun _sub(a: Any?, b: Any?): Any? = toDouble(a) - toDouble(b)\n");
        header.push_str("fun _mul(a: Any?, b: Any?): Any? = toDouble(a) * toDouble(b)\n");
        header.push_str("fun _div(a: Any?, b: Any?): Any? = toDouble(a) / toDouble(b)\n\n");

        header.push_str("fun _eq(a: Any?, b: Any?): Boolean {\n");
        header.push_str("    if (a == null || b == null) return a == b\n");
        header.push_str("    if (a is String || b is String) return toString(a) == toString(b)\n");
        header.push_str("    return toDouble(a) == toDouble(b)\n");
        header.push_str("}\n\n");

        header.push_str("fun _neq(a: Any?, b: Any?): Boolean = !_eq(a, b)\n");
        header.push_str("fun _lt(a: Any?, b: Any?): Boolean = toDouble(a) < toDouble(b)\n");
        header.push_str("fun _gt(a: Any?, b: Any?): Boolean = toDouble(a) > toDouble(b)\n");
        header.push_str("fun _lte(a: Any?, b: Any?): Boolean = toDouble(a) <= toDouble(b)\n");
        header.push_str("fun _gte(a: Any?, b: Any?): Boolean = toDouble(a) >= toDouble(b)\n");
        header.push_str("fun _and(a: Any?, b: Any?): Boolean = toBool(a) && toBool(b)\n");
        header.push_str("fun _or(a: Any?, b: Any?): Boolean = toBool(a) || toBool(b)\n\n");

        header.push_str("fun _index(base: Any?, index: Any?): Any? {\n");
        header.push_str("    val idx = toDouble(index).toInt()\n");
        header.push_str("    if (base is ArrayList<*>) return base[idx]\n");
        header.push_str("    if (base is String) return base[idx].toString()\n");
        header.push_str("    return null\n");
        header.push_str("}\n\n");

        header.push_str("fun _len(base: Any?): Int {\n");
        header.push_str("    if (base is ArrayList<*>) return base.size\n");
        header.push_str("    if (base is String) return base.length\n");
        header.push_str("    return 0\n");
        header.push_str("}\n\n");

        header.push_str("fun _damj(list: Any?): String {\n");
        header.push_str("    if (list is ArrayList<*>) {\n");
        header.push_str("        val sb = StringBuilder()\n");
        header.push_str("        for (o in list) sb.append(toString(o))\n");
        header.push_str("        return sb.toString()\n");
        header.push_str("    }\n");
        header.push_str("    return toString(list)\n");
        header.push_str("}\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("\nfun main(args: Array<String>) {\n");
            body.push_str("    try {\n");
            body.push_str("        sahar_sahar()\n");
            body.push_str("    } catch (e: Exception) {\n");
            body.push_str("        e.printStackTrace()\n");
            body.push_str("    }\n");
            body.push_str("}\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

// ----------------------------------------------------
// RUST CODE GENERATOR
// ----------------------------------------------------
pub struct RustCodeGen;

impl RustCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}let mut {} = {};\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let rust_name = if name == "sahar_sahar" { "sahar_sahar" } else { name };
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("{}: Val", p));
                }
                let mut res = format!("{}fn {}({}) -> Val {{\n", ind, rust_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}    Val::Null\n", ind));
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return Val::Null;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if ({}).to_bool() {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}", ind));

                for (elif_cond, elif_body) in else_ifs {
                    let elif_cond_str = self.gen_expr(elif_cond)?;
                    res.push_str(&format!(" else if ({}).to_bool() {{\n", elif_cond_str));
                    for s in elif_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}", ind));
                }

                if let Some(else_stmt) = else_branch {
                    res.push_str(" else {\n");
                    for s in else_stmt {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                } else {
                    res.push_str("\n");
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while ({}).to_bool() {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}let try_res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}));\n", ind));
                res.push_str(&format!("{}if let Err(e) = try_res {{\n", ind));
                res.push_str(&format!("{}    let err_msg = if let Some(s) = e.downcast_ref::<&str>() {{\n", ind));
                res.push_str(&format!("{}        s.to_string()\n", ind));
                res.push_str(&format!("{}    }} else if let Some(s) = e.downcast_ref::<String>() {{\n", ind));
                res.push_str(&format!("{}        s.clone()\n", ind));
                res.push_str(&format!("{}    }} else {{\n", ind));
                res.push_str(&format!("{}        \"Unknown error\".to_string()\n", ind));
                res.push_str(&format!("{}    }};\n", ind));
                res.push_str(&format!("{}    let mut {} = Val::Str(err_msg);\n", ind, err_name));
                res.push_str(&format!("{}    let _ = &{};\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(i) => Ok(format!("Val::Int({})", i)),
                Literal::Float(f) => Ok(format!("Val::Float({})", f)),
                Literal::String(s) => Ok(format!("Val::Str(\"{}\".to_string())", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(format!("Val::Bool({})", b)),
                Literal::Null => Ok("Val::Null".to_string()),
            },
            Expr::Identifier(name) => {
                if name == "daqet_galbi" {
                    Ok("print_var".to_string())
                } else {
                    Ok(name.clone())
                }
            }
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("{{ {} = {}; {}.clone() }}", name, val_str, name))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let method_name = match op {
                    Op::Add => "add",
                    Op::Sub => "sub",
                    Op::Mul => "mul",
                    Op::Div => "div",
                    Op::Eq => "eq_val",
                    Op::Neq => "neq_val",
                    Op::Lt => "lt_val",
                    Op::Gt => "gt_val",
                    Op::Lte => "lte_val",
                    Op::Gte => "gte_val",
                    Op::And => "and_val",
                    Op::Or => "or_val",
                };
                Ok(format!("({}).{}(&({}))", left_str, method_name, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                match op {
                    UnaryOp::Not => Ok(format!("Val::Bool(!({}).to_bool())", expr_str)),
                    UnaryOp::Neg => Ok(format!("Val::Float(-({}).to_float())", expr_str)),
                }
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("print_var(&({}))", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!(
                        "if !({}).to_bool() {{ panic!(\"Assertion failed: Love is not just talk!\"); }}",
                        arg_strs[0]
                    ))
                } else if callee == "sarkha" {
                    Ok(format!("panic!(\"{{}}\", ({}).to_string())", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("Val::Float(({}).to_float().abs())", arg_strs.join(", "))),
                        "sada" => Ok(format!("Val::Float(({}).to_float().round())", arg_strs.join(", "))),
                        "irtijali" => Ok("Val::Float(rand_float())".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("({}).len()", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("Val::Array(({}).to_string().split(&({}).to_string()).map(|s| Val::Str(s.to_string())).collect())", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("Val::Str(_damj(&({})))", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("({}).index(&({}))", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("Val::Array(vec![{}])", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for RustCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (Rust Target)\n\n");

        header.push_str("#[allow(dead_code)]\n");
        header.push_str("#[derive(Clone, Debug)]\n");
        header.push_str("enum Val {\n");
        header.push_str("    Int(i64),\n");
        header.push_str("    Float(f64),\n");
        header.push_str("    Str(String),\n");
        header.push_str("    Bool(bool),\n");
        header.push_str("    Array(Vec<Val>),\n");
        header.push_str("    Null,\n");
        header.push_str("}\n\n");

        header.push_str("impl Val {\n");
        header.push_str("    fn to_float(&self) -> f64 {\n");
        header.push_str("        match self {\n");
        header.push_str("            Val::Int(i) => *i as f64,\n");
        header.push_str("            Val::Float(f) => *f,\n");
        header.push_str("            Val::Bool(b) => if *b { 1.0 } else { 0.0 },\n");
        header.push_str("            Val::Str(s) => s.parse::<f64>().unwrap_or(0.0),\n");
        header.push_str("            _ => 0.0,\n");
        header.push_str("        }\n");
        header.push_str("    }\n\n");

        header.push_str("    fn to_bool(&self) -> bool {\n");
        header.push_str("        match self {\n");
        header.push_str("            Val::Bool(b) => *b,\n");
        header.push_str("            Val::Int(i) => *i != 0,\n");
        header.push_str("            Val::Float(f) => *f != 0.0,\n");
        header.push_str("            Val::Str(s) => !s.is_empty() && s != \"kizb\",\n");
        header.push_str("            Val::Null => false,\n");
        header.push_str("            Val::Array(arr) => !arr.is_empty(),\n");
        header.push_str("        }\n");
        header.push_str("    }\n\n");

        header.push_str("    fn to_string(&self) -> String {\n");
        header.push_str("        match self {\n");
        header.push_str("            Val::Null => \"fadi\".to_string(),\n");
        header.push_str("            Val::Bool(b) => if *b { \"akid\".to_string() } else { \"kizb\".to_string() },\n");
        header.push_str("            Val::Int(i) => i.to_string(),\n");
        header.push_str("            Val::Float(f) => {\n");
        header.push_str("                let s = f.to_string();\n");
        header.push_str("                if s.ends_with(\".0\") { s[..s.len()-2].to_string() } else { s }\n");
        header.push_str("            }\n");
        header.push_str("            Val::Str(s) => s.clone(),\n");
        header.push_str("            Val::Array(_) => \"[Array]\".to_string(),\n");
        header.push_str("        }\n");
        header.push_str("    }\n\n");

        header.push_str("    fn add(&self, other: &Val) -> Val {\n");
        header.push_str("        if let Val::Str(s1) = self {\n");
        header.push_str("            return Val::Str(format!(\"{}{}\", s1, other.to_string()));\n");
        header.push_str("        }\n");
        header.push_str("        if let Val::Str(s2) = other {\n");
        header.push_str("            return Val::Str(format!(\"{}{}\", self.to_string(), s2));\n");
        header.push_str("        }\n");
        header.push_str("        if let (Val::Array(a1), Val::Array(a2)) = (self, other) {\n");
        header.push_str("            let mut res = a1.clone();\n");
        header.push_str("            res.extend(a2.clone());\n");
        header.push_str("            return Val::Array(res);\n");
        header.push_str("        }\n");
        header.push_str("        Val::Float(self.to_float() + other.to_float())\n");
        header.push_str("    }\n\n");

        header.push_str("    fn sub(&self, other: &Val) -> Val { Val::Float(self.to_float() - other.to_float()) }\n");
        header.push_str("    fn mul(&self, other: &Val) -> Val { Val::Float(self.to_float() * other.to_float()) }\n");
        header.push_str("    fn div(&self, other: &Val) -> Val { Val::Float(self.to_float() / other.to_float()) }\n\n");

        header.push_str("    fn eq_val(&self, other: &Val) -> Val {\n");
        header.push_str("        let is_eq = match (self, other) {\n");
        header.push_str("            (Val::Null, Val::Null) => true,\n");
        header.push_str("            (Val::Str(s1), _) => s1 == &other.to_string(),\n");
        header.push_str("            (_, Val::Str(s2)) => &self.to_string() == s2,\n");
        header.push_str("            _ => self.to_float() == other.to_float(),\n");
        header.push_str("        };\n");
        header.push_str("        Val::Bool(is_eq)\n");
        header.push_str("    }\n\n");

        header.push_str("    fn neq_val(&self, other: &Val) -> Val { Val::Bool(!self.eq_val(other).to_bool()) }\n");
        header.push_str("    fn lt_val(&self, other: &Val) -> Val { Val::Bool(self.to_float() < other.to_float()) }\n");
        header.push_str("    fn gt_val(&self, other: &Val) -> Val { Val::Bool(self.to_float() > other.to_float()) }\n");
        header.push_str("    fn lte_val(&self, other: &Val) -> Val { Val::Bool(self.to_float() <= other.to_float()) }\n");
        header.push_str("    fn gte_val(&self, other: &Val) -> Val { Val::Bool(self.to_float() >= other.to_float()) }\n");
        header.push_str("    fn and_val(&self, other: &Val) -> Val { Val::Bool(self.to_bool() && other.to_bool()) }\n");
        header.push_str("    fn or_val(&self, other: &Val) -> Val { Val::Bool(self.to_bool() || other.to_bool()) }\n\n");

        header.push_str("    fn index(&self, idx: &Val) -> Val {\n");
        header.push_str("        let i = idx.to_float() as usize;\n");
        header.push_str("        match self {\n");
        header.push_str("            Val::Array(arr) => arr.get(i).cloned().unwrap_or(Val::Null),\n");
        header.push_str("            Val::Str(s) => s.chars().nth(i).map(|c| Val::Str(c.to_string())).unwrap_or(Val::Null),\n");
        header.push_str("            _ => Val::Null,\n");
        header.push_str("        }\n");
        header.push_str("    }\n\n");

        header.push_str("    fn len(&self) -> Val {\n");
        header.push_str("        match self {\n");
        header.push_str("            Val::Array(arr) => Val::Int(arr.len() as i64),\n");
        header.push_str("            Val::Str(s) => Val::Int(s.len() as i64),\n");
        header.push_str("            _ => Val::Int(0),\n");
        header.push_str("        }\n");
        header.push_str("    }\n");
        header.push_str("}\n\n");

        header.push_str("fn print_var(v: &Val) {\n");
        header.push_str("    println!(\"{}\", v.to_string());\n");
        header.push_str("}\n\n");

        header.push_str("fn rand_float() -> f64 {\n");
        header.push_str("    static mut SEED: u64 = 123456789;\n");
        header.push_str("    unsafe {\n");
        header.push_str("        SEED = SEED.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);\n");
        header.push_str("        (SEED >> 33) as f64 / 8589934592.0\n");
        header.push_str("    }\n");
        header.push_str("}\n\n");

        header.push_str("fn _damj(v: &Val) -> String {\n");
        header.push_str("    if let Val::Array(arr) = v {\n");
        header.push_str("        arr.iter().map(|item| item.to_string()).collect()\n");
        header.push_str("    } else {\n");
        header.push_str("        v.to_string()\n");
        header.push_str("    }\n");
        header.push_str("}\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("fn main() {\n");
            body.push_str("    std::panic::set_hook(Box::new(|_| {}));\n");
            body.push_str("    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {\n");
            body.push_str("        sahar_sahar();\n");
            body.push_str("    }));\n");
            body.push_str("}\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

pub struct CsCodeGen;

impl CsCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "    ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}object {} = {};\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let cs_name = if name == "sahar_sahar" { "sahar_sahar" } else { name };
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("object {}", p));
                }
                let mut res = format!("{}public static object {}({}) {{\n", ind, cs_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}    return null;\n", ind));
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return null;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if (ToBool({})) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));

                for (ei_cond, ei_body) in else_ifs {
                    let ei_cond_str = self.gen_expr(ei_cond)?;
                    res.push_str(&format!("{}else if (ToBool({})) {{\n", ind, ei_cond_str));
                    for s in ei_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                }

                if let Some(eb) = else_branch {
                    res.push_str(&format!("{}else {{\n", ind));
                    for s in eb {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while (ToBool({})) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch (Exception e) {{\n", ind));
                res.push_str(&format!("{}    object {} = e.Message;\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(n) => Ok(format!("((double){})", n)),
                Literal::Float(f) => Ok(format!("((double){})", f)),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(if *b { "true" } else { "false" }.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Identifier(name) => Ok(name.clone()),
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "Add",
                    Op::Sub => "Sub",
                    Op::Mul => "Mul",
                    Op::Div => "Div",
                    Op::Eq => "Eq",
                    Op::Neq => "Neq",
                    Op::Lt => "Lt",
                    Op::Gt => "Gt",
                    Op::Lte => "Lte",
                    Op::Gte => "Gte",
                    Op::And => "And",
                    Op::Or => "Or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                match op {
                    UnaryOp::Not => Ok(format!("(!ToBool({}))", expr_str)),
                    UnaryOp::Neg => Ok(format!("(-ToDouble({}))", expr_str)),
                }
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("PrintVar({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!("HobbiMeshHaky({})", arg_strs[0]))
                } else if callee == "sarkha" {
                    Ok(format!("Sarkha({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("Math.Abs(ToDouble({}))", arg_strs.join(", "))),
                        "sada" => Ok(format!("Math.Round(ToDouble({}))", arg_strs.join(", "))),
                        "irtijali" => Ok("(new Random()).NextDouble()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("Len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("new List<object>(ToString({}).Split(new string[]{{ToString({})}}, StringSplitOptions.None))", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("_damj({})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("Index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("new List<object> {{ {} }}", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for CsCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (C# Target)\n");
        header.push_str("using System;\n");
        header.push_str("using System.Collections.Generic;\n\n");
        header.push_str("public class temp_compiled {\n");
        header.push_str("    public static double ToDouble(object o) {\n");
        header.push_str("        if (o == null) return 0.0;\n");
        header.push_str("        if (o is double d) return d;\n");
        header.push_str("        if (o is int i) return (double)i;\n");
        header.push_str("        if (o is float f) return (double)f;\n");
        header.push_str("        if (o is string s) {\n");
        header.push_str("            double res;\n");
        header.push_str("            if (double.TryParse(s, out res)) return res;\n");
        header.push_str("            return 0.0;\n");
        header.push_str("        }\n");
        header.push_str("        if (o is bool b) return b ? 1.0 : 0.0;\n");
        header.push_str("        return 0.0;\n");
        header.push_str("    }\n\n");
        header.push_str("    public static bool ToBool(object o) {\n");
        header.push_str("        if (o == null) return false;\n");
        header.push_str("        if (o is bool b) return b;\n");
        header.push_str("        if (o is double d) return d != 0.0;\n");
        header.push_str("        if (o is int i) return i != 0;\n");
        header.push_str("        if (o is float f) return f != 0.0;\n");
        header.push_str("        if (o is string s) return !string.IsNullOrEmpty(s) && s != \"kizb\";\n");
        header.push_str("        return true;\n");
        header.push_str("    }\n\n");
        header.push_str("    public static string ToString(object o) {\n");
        header.push_str("        if (o == null) return \"fadi\";\n");
        header.push_str("        if (o is bool b) return b ? \"akid\" : \"kizb\";\n");
        header.push_str("        if (o is double d) {\n");
        header.push_str("            if (d == (long)d) return ((long)d).ToString();\n");
        header.push_str("            return d.ToString(System.Globalization.CultureInfo.InvariantCulture);\n");
        header.push_str("        }\n");
        header.push_str("        if (o is float f) {\n");
        header.push_str("            if (f == (long)f) return ((long)f).ToString();\n");
        header.push_str("            return f.ToString(System.Globalization.CultureInfo.InvariantCulture);\n");
        header.push_str("        }\n");
        header.push_str("        return o.ToString();\n");
        header.push_str("    }\n\n");
        header.push_str("    public static void PrintVar(object o) {\n");
        header.push_str("        Console.WriteLine(ToString(o));\n");
        header.push_str("    }\n\n");
        header.push_str("    public static object Add(object a, object b) {\n");
        header.push_str("        if (a is string || b is string) {\n");
        header.push_str("            return ToString(a) + ToString(b);\n");
        header.push_str("        }\n");
        header.push_str("        if (a is List<object> && b is List<object>) {\n");
        header.push_str("            var res = new List<object>((List<object>)a);\n");
        header.push_str("            res.AddRange((List<object>)b);\n");
        header.push_str("            return res;\n");
        header.push_str("        }\n");
        header.push_str("        return ToDouble(a) + ToDouble(b);\n");
        header.push_str("    }\n\n");
        header.push_str("    public static object Sub(object a, object b) => ToDouble(a) - ToDouble(b);\n");
        header.push_str("    public static object Mul(object a, object b) => ToDouble(a) * ToDouble(b);\n");
        header.push_str("    public static object Div(object a, object b) => ToDouble(a) / ToDouble(b);\n\n");
        header.push_str("    public static bool Eq(object a, object b) {\n");
        header.push_str("        if (a is string || b is string) {\n");
        header.push_str("            return ToString(a) == ToString(b);\n");
        header.push_str("        }\n");
        header.push_str("        return ToDouble(a) == ToDouble(b);\n");
        header.push_str("    }\n\n");
        header.push_str("    public static bool Neq(object a, object b) => !Eq(a, b);\n");
        header.push_str("    public static bool Lt(object a, object b) => ToDouble(a) < ToDouble(b);\n");
        header.push_str("    public static bool Gt(object a, object b) => ToDouble(a) > ToDouble(b);\n");
        header.push_str("    public static bool Lte(object a, object b) => ToDouble(a) <= ToDouble(b);\n");
        header.push_str("    public static bool Gte(object a, object b) => ToDouble(a) >= ToDouble(b);\n");
        header.push_str("    public static bool And(object a, object b) => ToBool(a) && ToBool(b);\n");
        header.push_str("    public static bool Or(object a, object b) => ToBool(a) || ToBool(b);\n\n");
        header.push_str("    public static object Len(object v) {\n");
        header.push_str("        if (v is string s) return (double)s.Length;\n");
        header.push_str("        if (v is List<object> l) return (double)l.Count;\n");
        header.push_str("        return 0.0;\n");
        header.push_str("    }\n\n");
        header.push_str("    public static object Index(object baseObj, object idx) {\n");
        header.push_str("        int i = (int)ToDouble(idx);\n");
        header.push_str("        if (baseObj is string s) {\n");
        header.push_str("            if (i >= 0 && i < s.Length) return s[i].ToString();\n");
        header.push_str("            return \"\";\n");
        header.push_str("        }\n");
        header.push_str("        if (baseObj is List<object> l) {\n");
        header.push_str("            if (i >= 0 && i < l.Count) return l[i];\n");
        header.push_str("            return null;\n");
        header.push_str("        }\n");
        header.push_str("        return null;\n");
        header.push_str("    }\n\n");
        header.push_str("    public static string _damj(object list) {\n");
        header.push_str("        if (list is List<object> l) {\n");
        header.push_str("            var parts = new List<string>();\n");
        header.push_str("            foreach (var item in l) parts.Add(ToString(item));\n");
        header.push_str("            return string.Join(\"\", parts);\n");
        header.push_str("        }\n");
        header.push_str("        return ToString(list);\n");
        header.push_str("    }\n\n");
        header.push_str("    public static object HobbiMeshHaky(object cond) {\n");
        header.push_str("        if (!ToBool(cond)) throw new Exception(\"Assertion failed: Love is not just talk!\");\n");
        header.push_str("        return null;\n");
        header.push_str("    }\n\n");
        header.push_str("    public static object Sarkha(object msg) {\n");
        header.push_str("        throw new Exception(ToString(msg));\n");
        header.push_str("    }\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 1)?);
        }

        if has_main {
            body.push_str("    public static void Main(string[] args) {\n");
            body.push_str("        sahar_sahar();\n");
            body.push_str("    }\n");
        }

        body.push_str("}\n");

        Ok(format!("{}{}", header, body))
    }
}

pub struct DartCodeGen;

impl DartCodeGen {
    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize) -> Result<String, String> {
        let ind = "  ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}dynamic {} = {};\n", ind, name, val_str))
            }
            Stmt::Assign { name, val } => {
                let val_str = self.gen_expr(val)?;
                Ok(format!("{}{} = {};\n", ind, name, val_str))
            }
            Stmt::FuncDecl { name, params, body } => {
                let dart_name = if name == "sahar_sahar" { "sahar_sahar" } else { name };
                let mut typed_params = Vec::new();
                for p in params {
                    typed_params.push(format!("dynamic {}", p));
                }
                let mut res = format!("{}{} ({}) {{\n", ind, dart_name, typed_params.join(", "));
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}  return null;\n", ind));
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}return {};\n", ind, val_str))
                } else {
                    Ok(format!("{}return null;\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if (_toBool({})) {{\n", ind, cond_str);
                for s in then_branch {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));

                for (ei_cond, ei_body) in else_ifs {
                    let ei_cond_str = self.gen_expr(ei_cond)?;
                    res.push_str(&format!("{}else if (_toBool({})) {{\n", ind, ei_cond_str));
                    for s in ei_body {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                }

                if let Some(eb) = else_branch {
                    res.push_str(&format!("{}else {{\n", ind));
                    for s in eb {
                        res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                    }
                    res.push_str(&format!("{}}}\n", ind));
                }
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while (_toBool({})) {{\n", ind, cond_str);
                for s in body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break;\n", ind)),
            Stmt::Continue => Ok(format!("{}continue;\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}try {{\n", ind);
                for s in try_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}} catch (e) {{\n", ind));
                res.push_str(&format!("{}  dynamic {} = e.toString().replaceFirst(RegExp(r'^Exception:\\s*'), '');\n", ind, err_name));
                for s in catch_body {
                    res.push_str(&self.gen_stmt(s, indent_level + 1)?);
                }
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                let expr_str = self.gen_expr(expr)?;
                Ok(format!("{}{};\n", ind, expr_str))
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(n) => Ok(format!("{}.0", n)),
                Literal::Float(f) => Ok(format!("{}", f)),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(if *b { "true" } else { "false" }.to_string()),
                Literal::Null => Ok("null".to_string()),
            },
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({} = {})", name, val_str))
            }
            Expr::Identifier(name) => Ok(name.clone()),
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("{}({}, {})", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                match op {
                    UnaryOp::Not => Ok(format!("(!_toBool({}))", expr_str)),
                    UnaryOp::Neg => Ok(format!("(-_toDouble({}))", expr_str)),
                }
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("printVar({})", arg_strs.join(", ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!("_hobbiMeshHaky({})", arg_strs[0]))
                } else if callee == "sarkha" {
                    Ok(format!("_sarkha({})", arg_strs.join(", ")))
                } else {
                    Ok(format!("{}({})", callee, arg_strs.join(", ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => Ok(format!("(_toDouble({})).abs()", arg_strs.join(", "))),
                        "sada" => Ok(format!("(_toDouble({})).round().toDouble()", arg_strs.join(", "))),
                        "irtijali" => Ok("math.Random().nextDouble()".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("_len({})", arg_strs.join(", "))),
                        "taqseem" => {
                            if arg_strs.len() != 2 {
                                return Err("haky.taqseem expects 2 arguments: (string, separator)".to_string());
                            }
                            Ok(format!("(_toString({})).split(_toString({}))", arg_strs[0], arg_strs[1]))
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("_damj({})", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                Ok(format!("_index({}, {})", base_str, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("[{}]", elem_strs.join(", ")))
            }
        }
    }
}

impl CodeGen for DartCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("// Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (Dart Target)\n");
        header.push_str("import 'dart:math' as math;\n\n");
        header.push_str("double _toDouble(dynamic v) {\n");
        header.push_str("  if (v == null) return 0.0;\n");
        header.push_str("  if (v is num) return v.toDouble();\n");
        header.push_str("  if (v is String) {\n");
        header.push_str("    return double.tryParse(v) ?? 0.0;\n");
        header.push_str("  }\n");
        header.push_str("  if (v is bool) return v ? 1.0 : 0.0;\n");
        header.push_str("  return 0.0;\n");
        header.push_str("}\n\n");
        header.push_str("bool _toBool(dynamic v) {\n");
        header.push_str("  if (v == null) return false;\n");
        header.push_str("  if (v is bool) return v;\n");
        header.push_str("  if (v is num) return v != 0;\n");
        header.push_str("  if (v is String) return v.isNotEmpty && v != \"kizb\";\n");
        header.push_str("  return true;\n");
        header.push_str("}\n\n");
        header.push_str("String _toString(dynamic v) {\n");
        header.push_str("  if (v == null) return \"fadi\";\n");
        header.push_str("  if (v is bool) return v ? \"akid\" : \"kizb\";\n");
        header.push_str("  if (v is double) {\n");
        header.push_str("    if (v == v.toInt()) return v.toInt().toString();\n");
        header.push_str("  }\n");
        header.push_str("  return v.toString();\n");
        header.push_str("}\n\n");
        header.push_str("void printVar(dynamic v) {\n");
        header.push_str("  print(_toString(v));\n");
        header.push_str("}\n\n");
        header.push_str("dynamic _add(dynamic a, dynamic b) {\n");
        header.push_str("  if (a is String || b is String) {\n");
        header.push_str("    return _toString(a) + _toString(b);\n");
        header.push_str("  }\n");
        header.push_str("  if (a is List && b is List) {\n");
        header.push_str("    return [...a, ...b];\n");
        header.push_str("  }\n");
        header.push_str("  return _toDouble(a) + _toDouble(b);\n");
        header.push_str("}\n\n");
        header.push_str("dynamic _sub(dynamic a, dynamic b) => _toDouble(a) - _toDouble(b);\n");
        header.push_str("dynamic _mul(dynamic a, dynamic b) => _toDouble(a) * _toDouble(b);\n");
        header.push_str("dynamic _div(dynamic a, dynamic b) => _toDouble(a) / _toDouble(b);\n\n");
        header.push_str("bool _eq(dynamic a, dynamic b) {\n");
        header.push_str("  if (a is String || b is String) {\n");
        header.push_str("    return _toString(a) == _toString(b);\n");
        header.push_str("  }\n");
        header.push_str("  return _toDouble(a) == _toDouble(b);\n");
        header.push_str("}\n\n");
        header.push_str("bool _neq(dynamic a, dynamic b) => !_eq(a, b);\n");
        header.push_str("bool _lt(dynamic a, dynamic b) => _toDouble(a) < _toDouble(b);\n");
        header.push_str("bool _gt(dynamic a, dynamic b) => _toDouble(a) > _toDouble(b);\n");
        header.push_str("bool _lte(dynamic a, dynamic b) => _toDouble(a) <= _toDouble(b);\n");
        header.push_str("bool _gte(dynamic a, dynamic b) => _toDouble(a) >= _toDouble(b);\n");
        header.push_str("bool _and(dynamic a, dynamic b) => _toBool(a) && _toBool(b);\n");
        header.push_str("bool _or(dynamic a, dynamic b) => _toBool(a) || _toBool(b);\n\n");
        header.push_str("dynamic _len(dynamic v) {\n");
        header.push_str("  if (v is String) return v.length.toDouble();\n");
        header.push_str("  if (v is List) return v.length.toDouble();\n");
        header.push_str("  return 0.0;\n");
        header.push_str("}\n\n");
        header.push_str("dynamic _index(dynamic baseObj, dynamic idx) {\n");
        header.push_str("  int i = _toDouble(idx).toInt();\n");
        header.push_str("  if (baseObj is String) {\n");
        header.push_str("    if (i >= 0 && i < baseObj.length) return baseObj[i];\n");
        header.push_str("    return \"\";\n");
        header.push_str("  }\n");
        header.push_str("  if (baseObj is List) {\n");
        header.push_str("    if (i >= 0 && i < baseObj.length) return baseObj[i];\n");
        header.push_str("    return null;\n");
        header.push_str("  }\n");
        header.push_str("  return null;\n");
        header.push_str("}\n\n");
        header.push_str("String _damj(dynamic list) {\n");
        header.push_str("  if (list is List) {\n");
        header.push_str("    return list.map((e) => _toString(e)).join(\"\");\n");
        header.push_str("  }\n");
        header.push_str("  return _toString(list);\n");
        header.push_str("}\n\n");
        header.push_str("dynamic _hobbiMeshHaky(dynamic cond) {\n");
        header.push_str("  if (!_toBool(cond)) {\n");
        header.push_str("    throw Exception(\"Assertion failed: Love is not just talk!\");\n");
        header.push_str("  }\n");
        header.push_str("  return null;\n");
        header.push_str("}\n\n");
        header.push_str("dynamic _sarkha(dynamic msg) {\n");
        header.push_str("  throw Exception(_toString(msg));\n");
        header.push_str("}\n\n");

        let mut body = String::new();
        let mut has_main = false;

        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
            body.push_str(&self.gen_stmt(stmt, 0)?);
        }

        if has_main {
            body.push_str("void main() {\n");
            body.push_str("  sahar_sahar();\n");
            body.push_str("}\n");
        }

        Ok(format!("{}{}", header, body))
    }
}

pub struct BashCodeGen;

impl BashCodeGen {
    fn gen_stmt_list(&self, stmts: &[Stmt], indent_level: usize, in_try: bool) -> Result<String, String> {
        let mut res = String::new();
        let ind = "  ".repeat(indent_level);
        for s in stmts {
            let s_str = self.gen_stmt(s, indent_level, in_try)?;
            res.push_str(&s_str);
            if !matches!(s, Stmt::FuncDecl { .. }) && !matches!(s, Stmt::Return { .. }) {
                if in_try {
                    res.push_str(&format!("{}if [ -n \"$_exception\" ]; then break; fi\n", ind));
                } else if indent_level > 0 {
                    res.push_str(&format!("{}if [ -n \"$_exception\" ]; then return 0; fi\n", ind));
                } else {
                    res.push_str(&format!("{}if [ -n \"$_exception\" ]; then echo \"$_exception\"; exit 1; fi\n", ind));
                }
            }
        }
        Ok(res)
    }

    fn gen_stmt(&self, stmt: &Stmt, indent_level: usize, in_try: bool) -> Result<String, String> {
        let ind = "  ".repeat(indent_level);
        match stmt {
            Stmt::VarDecl { name, val, .. } => {
                if let Expr::Array(elements) = val {
                    let mut elem_strs = Vec::new();
                    for elem in elements {
                        elem_strs.push(self.gen_expr(elem)?);
                    }
                    Ok(format!("{}{}=( {} )\n", ind, name, elem_strs.join(" ")))
                } else if let Expr::LibCall { lib, func, args } = val {
                    if lib == "haky" && func == "taqseem" {
                        let arg0 = self.gen_expr(&args[0])?;
                        let arg1 = self.gen_expr(&args[1])?;
                        Ok(format!("{}IFS={} read -r -a {} <<< {}\n", ind, arg1, name, arg0))
                    } else {
                        let val_str = self.gen_expr(val)?;
                        Ok(format!("{}{}={}\n", ind, name, val_str))
                    }
                } else {
                    let val_str = self.gen_expr(val)?;
                    Ok(format!("{}{}={}\n", ind, name, val_str))
                }
            }
            Stmt::Assign { name, val } => {
                if let Expr::Array(elements) = val {
                    let mut elem_strs = Vec::new();
                    for elem in elements {
                        elem_strs.push(self.gen_expr(elem)?);
                    }
                    Ok(format!("{}{}=( {} )\n", ind, name, elem_strs.join(" ")))
                } else {
                    let val_str = self.gen_expr(val)?;
                    Ok(format!("{}{}={}\n", ind, name, val_str))
                }
            }
            Stmt::FuncDecl { name, params, body } => {
                let mut res = format!("{}{}() {{\n", ind, name);
                for (i, p) in params.iter().enumerate() {
                    res.push_str(&format!("{}  local {}=\"${}\"\n", ind, p, i + 1));
                }
                res.push_str(&self.gen_stmt_list(body, indent_level + 1, false)?);
                res.push_str(&format!("{}  return 0\n", ind));
                res.push_str(&format!("{}}}\n", ind));
                Ok(res)
            }
            Stmt::Return(val) => {
                if let Some(v) = val {
                    let val_str = self.gen_expr(v)?;
                    Ok(format!("{}echo {}; return 0\n", ind, val_str))
                } else {
                    Ok(format!("{}return 0\n", ind))
                }
            }
            Stmt::If {
                cond,
                then_branch,
                else_ifs,
                else_branch,
            } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}if _to_bool {}; then\n", ind, cond_str);
                res.push_str(&self.gen_stmt_list(then_branch, indent_level + 1, in_try)?);

                for (ei_cond, ei_body) in else_ifs {
                    let ei_cond_str = self.gen_expr(ei_cond)?;
                    res.push_str(&format!("{}elif _to_bool {}; then\n", ind, ei_cond_str));
                    res.push_str(&self.gen_stmt_list(ei_body, indent_level + 1, in_try)?);
                }

                if let Some(eb) = else_branch {
                    res.push_str(&format!("{}else\n", ind));
                    res.push_str(&self.gen_stmt_list(eb, indent_level + 1, in_try)?);
                }
                res.push_str(&format!("{}fi\n", ind));
                Ok(res)
            }
            Stmt::While { cond, body } => {
                let cond_str = self.gen_expr(cond)?;
                let mut res = format!("{}while _to_bool {}; do\n", ind, cond_str);
                res.push_str(&self.gen_stmt_list(body, indent_level + 1, in_try)?);
                res.push_str(&format!("{}done\n", ind));
                Ok(res)
            }
            Stmt::Break => Ok(format!("{}break\n", ind)),
            Stmt::Continue => Ok(format!("{}continue\n", ind)),
            Stmt::TryCatch {
                try_body,
                err_name,
                catch_body,
            } => {
                let mut res = format!("{}while :\n{}do\n", ind, ind);
                res.push_str(&self.gen_stmt_list(try_body, indent_level + 1, true)?);
                res.push_str(&format!("{}  break\n{}done\n", ind, ind));
                res.push_str(&format!("{}if [ -n \"$_exception\" ]; then\n", ind));
                res.push_str(&format!("{}  local {}=\"$_exception\"\n", ind, err_name));
                res.push_str(&format!("{}  _exception=\"\"\n", ind));
                res.push_str(&self.gen_stmt_list(catch_body, indent_level + 1, in_try)?);
                res.push_str(&format!("{}fi\n", ind));
                Ok(res)
            }
            Stmt::Expr(expr) => {
                if let Expr::Call { callee, args } = expr {
                    let mut arg_strs = Vec::new();
                    for arg in args {
                        arg_strs.push(self.gen_expr(arg)?);
                    }
                    if callee == "daqet_galbi" {
                        Ok(format!("{}_daqet_galbi {}\n", ind, arg_strs.join(" ")))
                    } else if callee == "hobbi_mesh_haky" {
                        if arg_strs.is_empty() {
                            return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                        }
                        Ok(format!("{}_hobbi_mesh_haky {}\n", ind, arg_strs[0]))
                    } else if callee == "sarkha" {
                        Ok(format!("{}_sarkha {}\n", ind, arg_strs.join(" ")))
                    } else {
                        Ok(format!("{}{} {}\n", ind, callee, arg_strs.join(" ")))
                    }
                } else {
                    let expr_str = self.gen_expr(expr)?;
                    Ok(format!("{}{}\n", ind, expr_str))
                }
            }
        }
    }

    fn gen_expr(&self, expr: &Expr) -> Result<String, String> {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(n) => Ok(format!("\"{}\"", n)),
                Literal::Float(f) => Ok(format!("\"{}\"", f)),
                Literal::String(s) => Ok(format!("\"{}\"", s.replace("\"", "\\\""))),
                Literal::Bool(b) => Ok(if *b { "\"akid\"" } else { "\"kizb\"" }.to_string()),
                Literal::Null => Ok("\"fadi\"".to_string()),
            },
            Expr::Identifier(name) => Ok(format!("\"${}\"", name)),
            Expr::Assign { name, value } => {
                let val_str = self.gen_expr(value)?;
                Ok(format!("({}=\"{}\")", name, val_str))
            }
            Expr::Binary { left, op, right } => {
                let left_str = self.gen_expr(left)?;
                let right_str = self.gen_expr(right)?;
                let func_name = match op {
                    Op::Add => "_add",
                    Op::Sub => "_sub",
                    Op::Mul => "_mul",
                    Op::Div => "_div",
                    Op::Eq => "_eq",
                    Op::Neq => "_neq",
                    Op::Lt => "_lt",
                    Op::Gt => "_gt",
                    Op::Lte => "_lte",
                    Op::Gte => "_gte",
                    Op::And => "_and",
                    Op::Or => "_or",
                };
                Ok(format!("\"$({} {} {})\"", func_name, left_str, right_str))
            }
            Expr::Unary { op, expr } => {
                let expr_str = self.gen_expr(expr)?;
                match op {
                    UnaryOp::Not => Ok(format!("\"$(( ! $(_to_bool_val {}) ))\"", expr_str)),
                    UnaryOp::Neg => Ok(format!("\"$(_negate {})\"", expr_str)),
                }
            }
            Expr::Call { callee, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                if callee == "daqet_galbi" {
                    Ok(format!("_daqet_galbi {}", arg_strs.join(" ")))
                } else if callee == "hobbi_mesh_haky" {
                    if arg_strs.is_empty() {
                        return Err("hobbi_mesh_haky expects at least 1 condition".to_string());
                    }
                    Ok(format!("_hobbi_mesh_haky {}", arg_strs[0]))
                } else if callee == "sarkha" {
                    Ok(format!("_sarkha {}", arg_strs.join(" ")))
                } else {
                    Ok(format!("\"$({} {})\"", callee, arg_strs.join(" ")))
                }
            }
            Expr::LibCall { lib, func, args } => {
                let mut arg_strs = Vec::new();
                for arg in args {
                    arg_strs.push(self.gen_expr(arg)?);
                }
                match lib.as_str() {
                    "abou_chedid" => match func.as_str() {
                        "mutlaq" => {
                            let val = &arg_strs[0];
                            Ok(format!("\"$(_mutlaq {})\"", val))
                        }
                        "sada" => {
                            let val = &arg_strs[0];
                            Ok(format!("\"$(printf \"%.0f\" {})\"", val))
                        }
                        "irtijali" => Ok("\"0.5\"".to_string()),
                        _ => Err(format!("Unknown function abou_chedid.{}", func)),
                    },
                    "haky" => match func.as_str() {
                        "tul" => Ok(format!("\"$(_len {})\"", arg_strs.join(" "))),
                        "taqseem" => {
                            Err("haky.taqseem is handled at statement level".to_string())
                        }
                        "damj" => {
                            if arg_strs.len() != 1 {
                                return Err("haky.damj expects 1 argument: (list_of_strings)".to_string());
                            }
                            Ok(format!("\"$(_damj {})\"", arg_strs[0]))
                        }
                        _ => Err(format!("Unknown function haky.{}", func)),
                    },
                    _ => Err(format!("Unknown library {}", lib)),
                }
            }
            Expr::Index { base, index } => {
                let base_str = self.gen_expr(base)?;
                let index_str = self.gen_expr(index)?;
                let base_name = base_str.replace("\"", "").replace("$", "");
                Ok(format!("\"${{{}[$(_to_int {})]}}\"", base_name, index_str))
            }
            Expr::Array(elements) => {
                let mut elem_strs = Vec::new();
                for elem in elements {
                    elem_strs.push(self.gen_expr(elem)?);
                }
                Ok(format!("\"( {} )\"", elem_strs.join(" ")))
            }
        }
    }
}

impl CodeGen for BashCodeGen {
    fn generate(&self, ast: &[Stmt]) -> Result<String, String> {
        let mut header = String::new();
        header.push_str("#!/bin/bash\n");
        header.push_str("# Transpiled from Pascalelang (.paslang) inspired by Pascale Machaalani (Bash Target)\n\n");
        header.push_str("_exception=\"\"\n\n");

        header.push_str("_to_double() {\n");
        header.push_str("  local v=\"$1\"\n");
        header.push_str("  if [ -z \"$v\" ] || [ \"$v\" = \"fadi\" ]; then\n");
        header.push_str("    echo \"0.0\"\n");
        header.push_str("  elif [ \"$v\" = \"akid\" ]; then\n");
        header.push_str("    echo \"1.0\"\n");
        header.push_str("  elif [ \"$v\" = \"kizb\" ]; then\n");
        header.push_str("    echo \"0.0\"\n");
        header.push_str("  else\n");
        header.push_str("    echo \"$v\"\n");
        header.push_str("  fi\n");
        header.push_str("}\n\n");

        header.push_str("_to_bool() {\n");
        header.push_str("  local v=\"$1\"\n");
        header.push_str("  if [ -z \"$v\" ] || [ \"$v\" = \"fadi\" ] || [ \"$v\" = \"kizb\" ] || [ \"$v\" = \"0\" ] || [ \"$v\" = \"0.0\" ]; then\n");
        header.push_str("    return 1\n");
        header.push_str("  fi\n");
        header.push_str("  return 0\n");
        header.push_str("}\n\n");

        header.push_str("_to_bool_val() {\n");
        header.push_str("  if _to_bool \"$1\"; then echo \"1\"; else echo \"0\"; fi\n");
        header.push_str("}\n\n");

        header.push_str("_to_string() {\n");
        header.push_str("  local v=\"$1\"\n");
        header.push_str("  if [ -z \"$v\" ] || [ \"$v\" = \"fadi\" ]; then\n");
        header.push_str("    echo \"fadi\"\n");
        header.push_str("  elif [ \"$v\" = \"akid\" ]; then\n");
        header.push_str("    echo \"akid\"\n");
        header.push_str("  elif [ \"$v\" = \"kizb\" ]; then\n");
        header.push_str("    echo \"kizb\"\n");
        header.push_str("  else\n");
        header.push_str("    echo \"$v\"\n");
        header.push_str("  fi\n");
        header.push_str("}\n\n");

        header.push_str("_to_int() {\n");
        header.push_str("  local v=\"$1\"\n");
        header.push_str("  printf \"%.0f\" \"$v\"\n");
        header.push_str("}\n\n");

        header.push_str("_daqet_galbi() {\n");
        header.push_str("  echo \"$@\"\n");
        header.push_str("}\n\n");

        header.push_str("_add() {\n");
        header.push_str("  local a=\"$1\"\n");
        header.push_str("  local b=\"$2\"\n");
        header.push_str("  if [[ ! \"$a\" =~ ^-?[0-9]+(\\.[0-9]+)?$ ]] || [[ ! \"$b\" =~ ^-?[0-9]+(\\.[0-9]+)?$ ]]; then\n");
        header.push_str("    echo \"$(_to_string \"$a\")$(_to_string \"$b\")\"\n");
        header.push_str("  else\n");
        header.push_str("    if [[ \"$a\" == *.* ]] || [[ \"$b\" == *.* ]]; then\n");
        header.push_str("      local a_int=\"${a%%.*}\"\n");
        header.push_str("      local a_dec=\"${a#*.}\"\n");
        header.push_str("      if [ \"$a_dec\" = \"$a\" ]; then a_dec=\"0\"; fi\n");
        header.push_str("      local b_int=\"${b%%.*}\"\n");
        header.push_str("      local b_dec=\"${b#*.}\"\n");
        header.push_str("      if [ \"$b_dec\" = \"$b\" ]; then b_dec=\"0\"; fi\n");
        header.push_str("      a_dec=\"${a_dec}000\"; a_dec=\"${a_dec:0:3}\"\n");
        header.push_str("      b_dec=\"${b_dec}000\"; b_dec=\"${b_dec:0:3}\"\n");
        header.push_str("      a_dec=$((10#$a_dec))\n");
        header.push_str("      b_dec=$((10#$b_dec))\n");
        header.push_str("      local sum_int=$((a_int + b_int))\n");
        header.push_str("      local sum_dec=$((a_dec + b_dec))\n");
        header.push_str("      if [ $sum_dec -ge 1000 ]; then\n");
        header.push_str("        sum_int=$((sum_int + 1))\n");
        header.push_str("        sum_dec=$((sum_dec - 1000))\n");
        header.push_str("      fi\n");
        header.push_str("      local sum_dec_str=$(printf \"%03d\" $sum_dec)\n");
        header.push_str("      sum_dec_str=\"${sum_dec_str%%0}\"\n");
        header.push_str("      sum_dec_str=\"${sum_dec_str%%0}\"\n");
        header.push_str("      if [ \"$sum_dec_str\" = \"0\" ] || [ -z \"$sum_dec_str\" ]; then\n");
        header.push_str("        echo \"$sum_int\"\n");
        header.push_str("      else\n");
        header.push_str("        echo \"$sum_int.$sum_dec_str\"\n");
        header.push_str("      fi\n");
        header.push_str("    else\n");
        header.push_str("      echo \"$((a + b))\"\n");
        header.push_str("    fi\n");
        header.push_str("  fi\n");
        header.push_str("}\n\n");

        header.push_str("_sub() { echo \"$(( $1 - $2 ))\"; }\n");
        header.push_str("_mul() { echo \"$(( $1 * $2 ))\"; }\n");
        header.push_str("_div() { echo \"$(( $1 / $2 ))\"; }\n\n");

        header.push_str("_eq() { if [ \"$1\" = \"$2\" ]; then echo \"akid\"; else echo \"kizb\"; fi; }\n");
        header.push_str("_neq() { if [ \"$(_eq \"$1\" \"$2\")\" = \"akid\" ]; then echo \"kizb\"; else echo \"akid\"; fi; }\n");
        header.push_str("_lt() { if [ $(( $1 < $2 )) -ne 0 ]; then echo \"akid\"; else echo \"kizb\"; fi; }\n");
        header.push_str("_gt() { if [ $(( $1 > $2 )) -ne 0 ]; then echo \"akid\"; else echo \"kizb\"; fi; }\n");
        header.push_str("_lte() { if [ $(( $1 <= $2 )) -ne 0 ]; then echo \"akid\"; else echo \"kizb\"; fi; }\n");
        header.push_str("_gte() { if [ $(( $1 >= $2 )) -ne 0 ]; then echo \"akid\"; else echo \"kizb\"; fi; }\n");
        header.push_str("_and() { if _to_bool \"$1\" && _to_bool \"$2\"; then echo \"akid\"; else echo \"kizb\"; fi; }\n");
        header.push_str("_or() { if _to_bool \"$1\" || _to_bool \"$2\"; then echo \"akid\"; else echo \"kizb\"; fi; }\n\n");

        header.push_str("_len() { echo \"${#1}\"; }\n");
        header.push_str("_mutlaq() { echo \"${1#-}\"; }\n");
        header.push_str("_negate() { local v=\"$1\"; if [[ \"$v\" == -* ]]; then echo \"${v#-}\"; else echo \"-$v\"; fi; }\n\n");

        header.push_str("_hobbi_mesh_haky() {\n");
        header.push_str("  if ! _to_bool \"$1\"; then\n");
        header.push_str("    _exception=\"Assertion failed: Love is not just talk!\"\n");
        header.push_str("  fi\n");
        header.push_str("}\n\n");

        header.push_str("_sarkha() {\n");
        header.push_str("  _exception=\"$1\"\n");
        header.push_str("}\n\n");

        let mut has_main = false;
        for stmt in ast {
            if let Stmt::FuncDecl { name, .. } = stmt {
                if name == "sahar_sahar" {
                    has_main = true;
                }
            }
        }
        let mut body = self.gen_stmt_list(ast, 0, false)?;

        if has_main {
            body.push_str("sahar_sahar\n");
            body.push_str("if [ -n \"$_exception\" ]; then echo \"$_exception\"; exit 1; fi\n");
        }

        Ok(format!("{}{}", header, body))
    }
}


