mod ast;
mod lexer;
mod parser;
mod codegen;

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use lexer::Lexer;
use parser::Parser;
use codegen::{CodeGen, PythonCodeGen, JavaScriptCodeGen, GoCodeGen, CppCodeGen, TypeScriptCodeGen, PhpCodeGen, JavaCodeGen, RubyCodeGen, KotlinCodeGen, RustCodeGen, CsCodeGen, DartCodeGen, BashCodeGen};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        return;
    }

    let command = &args[1];
    match command.as_str() {
        "help" | "--help" | "-h" => {
            print_help();
        }
        "version" | "--version" | "-v" => {
            print_version();
        }
        "compile" => {
            if args.iter().any(|arg| arg == "--help" || arg == "-h") {
                print_compile_help();
                return;
            }
            if args.len() < 3 {
                eprintln!("Error: compile command expects an input file path.");
                eprintln!("Usage: pascalelang compile <file.paslang> [--target <target>] [--output <output_file>]");
                std::process::exit(1);
            }
            let input_path = &args[2];
            let (target, output_path) = parse_compile_options(&args[3..]);
            if let Err(e) = compile_file(input_path, &target, output_path.as_deref()) {
                eprintln!("Compilation Error: {}", e);
                std::process::exit(1);
            }
        }
        "run" => {
            if args.iter().any(|arg| arg == "--help" || arg == "-h") {
                print_run_help();
                return;
            }
            if args.len() < 3 {
                eprintln!("Error: run command expects an input file path.");
                eprintln!("Usage: pascalelang run <file.paslang> [--target <target>]");
                std::process::exit(1);
            }
            let input_path = &args[2];
            let target = parse_run_options(&args[3..]);
            if let Err(e) = run_file(input_path, &target) {
                eprintln!("Execution Error: {}", e);
                std::process::exit(1);
            }
        }
        _ => {
            // Treat the argument as a file to quickly run if it ends with .paslang or file exists
            let path = Path::new(command);
            if path.exists() && path.extension().and_then(|s| s.to_str()) == Some("paslang") {
                let target = parse_run_options(&args[2..]);
                if let Err(e) = run_file(command, &target) {
                    eprintln!("Execution Error: {}", e);
                    std::process::exit(1);
                }
            } else {
                eprintln!("Unknown command or file: '{}'", command);
                eprintln!("Type 'pascalelang help' to see available commands.");
                std::process::exit(1);
            }
        }
    }
}

fn print_compile_help() {
    println!("Usage: pascalelang compile <file.paslang> [--target <target>] [--output <output_path>]");
    println!();
    println!("Description:");
    println!("  Transpiles a Pascalelang (.paslang) source file into the specified target language.");
    println!();
    println!("Options:");
    println!("  -t, --target <target>   The programming language to transpile to. Choices:");
    println!("                           python, javascript (js), typescript (ts), go, php,");
    println!("                           cpp, java, ruby (rb), kotlin (kt), rust (rs),");
    println!("                           csharp (cs), dart, bash (sh).");
    println!("                           Default: python.");
    println!("  -o, --output <path>     The path to write the compiled/transpiled output to.");
    println!("                           If omitted, compilation prints to screen or creates no file.");
    println!("  -h, --help              Show this help message.");
}

fn print_run_help() {
    println!("Usage: pascalelang run <file.paslang> [--target <target>]");
    println!();
    println!("Description:");
    println!("  Compiles and runs a Pascalelang (.paslang) source file in-memory using the target runner.");
    println!();
    println!("Options:");
    println!("  -t, --target <target>   The backend target to transpile to and run.");
    println!("                           python, javascript (js), typescript (ts), go, php,");
    println!("                           cpp, java, ruby (rb), kotlin (kt), rust (rs),");
    println!("                           csharp (cs), dart, bash (sh).");
    println!("                           Default: python.");
    println!("  -h, --help              Show this help message.");
}

fn print_version() {
    println!("Pascalelang CLI version 1.0.0");
    println!("Inspired by the elegant Lebanese pop icon Pascale Machaalani 🎤✨");
    println!("Powered by Rust and Melhem Abou Chedid's musical logic.");
}

fn print_help() {
    println!("===============================================================================");
    println!("   🎤 PASCALELANG CLI - ELEGANT COMPILER & RUNNER FOR THE DIRES-FREE DEV 🎤   ");
    println!("===============================================================================");
    println!("Pascalelang is a high-level programming language inspired by the career,");
    println!("songs, and style of the elegant Lebanese diva Pascale Machaalani.");
    println!("It compiles to clean, standard target languages like Python, JavaScript, Go, and C++.");
    println!();
    println!("USAGE:");
    println!("  pascalelang compile <file.paslang> [--target <target>] [--output <output_path>]");
    println!("  pascalelang run <file.paslang> [--target <target>]");
    println!("  pascalelang help");
    println!("  pascalelang version");
    println!();
    println!("OPTIONS FOR TARGET (-t / --target):");
    println!("  python (default)  - Transpiles to Python 3");
    println!("  javascript / js   - Transpiles to Node.js/JavaScript");
    println!("  typescript / ts   - Transpiles to TypeScript");
    println!("  go                - Transpiles to Go lang");
    println!("  php               - Transpiles to PHP");
    println!("  cpp               - Transpiles to modern C++20");
    println!("  java              - Transpiles to Java");
    println!("  ruby / rb         - Transpiles to Ruby");
    println!("  kotlin / kt       - Transpiles to Kotlin");
    println!("  rust / rs         - Transpiles to Rust");
    println!("  csharp / cs       - Transpiles to C#");
    println!("  dart              - Transpiles to Dart");
    println!("  bash / sh         - Transpiles to Bash script");
    println!();
    println!("PASCALELANG LANGUAGE KEYWORDS & SPECIFICATION:");
    println!("  sahar_sahar      - Program entry point, equivalent to 'main()' function.");
    println!("                     Inspired by her 1991 breakthrough debut album 'Sahar Sahar'.");
    println!("  khayala          - Declare a mutable variable. Inspired by her 2001 hit 'Khayala'.");
    println!("  nour_el_shams    - Declare an immutable constant. Inspired by 'Nour El Shams' (1999).");
    println!("  melhem           - Declare a function, named after composer Melhem Abou Chedid.");
    println!("  tazakar          - Return statement, named after 'Tazakar' ('Remember').");
    println!("  iza / walla_iza  - 'if' and 'else if' conditional branch structures.");
    println!("  illa             - 'else' fallback conditional structure.");
    println!("  sahar            - Loop construct (while), meaning staying up late.");
    println!("  khalas / kammel  - 'break' and 'continue' statements for loops.");
    println!("  daqet_galbi      - Output / print statement. Named after her hit 'Daqet Galbi'.");
    println!("  hobbi_mesh_haky  - Assertion, verifying that truth is real ('My Love is Not Just Talk').");
    println!("  sarkha           - Throw/raise an error. Arabic for scream/outcry.");
    println!("  jarrib / samah   - Try-catch block. Gracefully handle errors and forgive.");
    println!("  akid / kizb      - Boolean 'true' and 'false'.");
    println!("  fadi             - Null/none value, representing empty/void.");
    println!();
    println!("STANDARD LIBRARY MODULES:");
    println!("  abou_chedid      - Math computations: mutlaq (abs), sada (round), irtijali (rand).");
    println!("  haky             - String operations: tul (len), taqseem (split), damj (join).");
    println!();
    println!("EXAMPLES:");
    println!("  Run a file immediately:");
    println!("    pascalelang run hello.paslang --target python");
    println!();
    println!("  Compile to Javascript:");
    println!("    pascalelang compile program.paslang --target js --output output.js");
    println!("===============================================================================");
}

fn parse_compile_options(args: &[String]) -> (String, Option<String>) {
    let mut target = "python".to_string();
    let mut output = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--target" | "-t" => {
                if i + 1 < args.len() {
                    target = args[i + 1].to_lowercase();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--output" | "-o" => {
                if i + 1 < args.len() {
                    output = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    (target, output)
}

fn parse_run_options(args: &[String]) -> String {
    let mut target = "python".to_string();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--target" | "-t" => {
                if i + 1 < args.len() {
                    target = args[i + 1].to_lowercase();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    target
}

fn compile_file(input_path: &str, target: &str, output_path: Option<&str>) -> Result<String, String> {
    let source_code = fs::read_to_string(input_path)
        .map_err(|e| format!("Failed to read input file '{}': {}", input_path, e))?;

    // Lexing
    let mut lexer = Lexer::new(&source_code);
    let mut tokens = Vec::new();
    loop {
        match lexer.next_token() {
            Ok(tok_info) => {
                let is_eof = matches!(tok_info.token, lexer::Token::EOF);
                tokens.push(tok_info);
                if is_eof {
                    break;
                }
            }
            Err(e) => return Err(format!("Lexer error: {}", e)),
        }
    }

    // Parsing
    let mut parser = Parser::new(tokens);
    let ast = parser.parse()?;

    // Code generation
    let generated_code = match target {
        "python" | "py" => PythonCodeGen.generate(&ast)?,
        "javascript" | "js" | "node" => JavaScriptCodeGen.generate(&ast)?,
        "typescript" | "ts" => TypeScriptCodeGen.generate(&ast)?,
        "go" | "golang" => GoCodeGen.generate(&ast)?,
        "php" => PhpCodeGen.generate(&ast)?,
        "cpp" | "c++" => CppCodeGen.generate(&ast)?,
        "java" => JavaCodeGen.generate(&ast)?,
        "ruby" | "rb" => RubyCodeGen.generate(&ast)?,
        "kotlin" | "kt" => KotlinCodeGen.generate(&ast)?,
        "rust" | "rs" => RustCodeGen.generate(&ast)?,
        "csharp" | "cs" => CsCodeGen.generate(&ast)?,
        "dart" => DartCodeGen.generate(&ast)?,
        "bash" | "sh" => BashCodeGen.generate(&ast)?,
        _ => return Err(format!("Unsupported compile target '{}'. Supported targets: python, javascript, typescript, go, php, cpp, java, ruby, kotlin, rust, csharp, dart, bash", target)),
    };

    // Save output
    if let Some(out_p) = output_path {
        fs::write(out_p, &generated_code)
            .map_err(|e| format!("Failed to write generated code to '{}': {}", out_p, e))?;
    }

    Ok(generated_code)
}

fn run_file(input_path: &str, target: &str) -> Result<(), String> {
    let generated_code = compile_file(input_path, target, None)?;

    // We write to a temporary file in the current directory and clean it up
    let temp_filename = match target {
        "python" | "py" => "temp_compiled.py",
        "javascript" | "js" | "node" => "temp_compiled.js",
        "typescript" | "ts" => "temp_compiled.ts",
        "go" | "golang" => "temp_compiled.go",
        "php" => "temp_compiled.php",
        "cpp" | "c++" => "temp_compiled.cpp",
        "java" => "temp_compiled.java",
        "ruby" | "rb" => "temp_compiled.rb",
        "kotlin" | "kt" => "temp_compiled.kt",
        "rust" | "rs" => "temp_compiled.rs",
        "csharp" | "cs" => "temp_compiled.cs",
        "dart" => "temp_compiled.dart",
        "bash" | "sh" => "temp_compiled.sh",
        _ => return Err(format!("Unsupported target compiler/interpreter: '{}'", target)),
    };

    fs::write(temp_filename, &generated_code)
        .map_err(|e| format!("Failed to write temporary execution file: {}", e))?;

    let res = execute_target(target, temp_filename);

    // Clean up temporary file
    let _ = fs::remove_file(temp_filename);
    if target == "cpp" || target == "c++" || target == "rust" || target == "rs" {
        let _ = fs::remove_file("temp_compiled_bin");
    }
    if target == "csharp" || target == "cs" {
        let _ = fs::remove_file("temp_compiled.exe");
    }
    if target == "java" {
        let _ = fs::remove_file("temp_compiled.class");
    }
    if target == "kotlin" || target == "kt" {
        let _ = fs::remove_file("temp_compiled.jar");
    }

    res
}

fn execute_target(target: &str, filename: &str) -> Result<(), String> {
    match target {
        "python" | "py" => {
            let status = Command::new("python3")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to execute python3: {}", e))?;
            if !status.success() {
                return Err("Python script exited with an error status.".to_string());
            }
        }
        "javascript" | "js" | "node" => {
            let status = Command::new("node")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to execute node: {}", e))?;
            if !status.success() {
                return Err("Node script exited with an error status.".to_string());
            }
        }
        "typescript" | "ts" => {
            let compile_status = Command::new("npx")
                .args(["-y", "-p", "typescript", "tsc", filename, "--target", "es2022", "--module", "commonjs"])
                .status()
                .map_err(|e| format!("Failed to compile TypeScript source: {}", e))?;

            if !compile_status.success() {
                return Err("TypeScript compilation failed.".to_string());
            }

            let js_filename = filename.replace(".ts", ".js");
            let run_status = Command::new("node")
                .arg(&js_filename)
                .status()
                .map_err(|e| format!("Failed to execute compiled JavaScript: {}", e))?;

            let _ = fs::remove_file(js_filename);

            if !run_status.success() {
                return Err("Compiled JavaScript exited with an error status.".to_string());
            }
        }
        "go" | "golang" => {
            let status = Command::new("go")
                .args(["run", filename])
                .status()
                .map_err(|e| format!("Failed to execute go run: {}", e))?;
            if !status.success() {
                return Err("Go program exited with an error status.".to_string());
            }
        }
        "php" => {
            let status = Command::new("php")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to execute php: {}", e))?;
            if !status.success() {
                return Err("PHP script exited with an error status.".to_string());
            }
        }
        "cpp" | "c++" => {
            // Compile using g++
            let compile_status = Command::new("g++")
                .args(["-std=c++20", filename, "-o", "temp_compiled_bin"])
                .status()
                .map_err(|e| format!("Failed to compile C++ source using g++: {}", e))?;

            if !compile_status.success() {
                return Err("G++ compilation failed.".to_string());
            }

            // Execute binary
            let run_status = Command::new("./temp_compiled_bin")
                .status()
                .map_err(|e| format!("Failed to execute compiled binary: {}", e))?;

            if !run_status.success() {
                return Err("Compiled binary exited with an error status.".to_string());
            }
        }
        "java" => {
            // Compile using javac
            let compile_status = Command::new("javac")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to compile Java source using javac: {}", e))?;

            if !compile_status.success() {
                return Err("Java compilation failed.".to_string());
            }

            // Execute class using java
            let run_status = Command::new("java")
                .arg("temp_compiled")
                .status()
                .map_err(|e| format!("Failed to execute java class: {}", e))?;

            if !run_status.success() {
                return Err("Java class exited with an error status.".to_string());
            }
        }
        "ruby" | "rb" => {
            let status = Command::new("ruby")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to execute ruby: {}", e))?;
            if !status.success() {
                return Err("Ruby script exited with an error status.".to_string());
            }
        }
        "kotlin" | "kt" => {
            // Compile using kotlinc
            let compile_status = Command::new("kotlinc")
                .args([filename, "-include-runtime", "-d", "temp_compiled.jar"])
                .status()
                .map_err(|e| format!("Failed to compile Kotlin source using kotlinc: {}", e))?;

            if !compile_status.success() {
                return Err("Kotlin compilation failed.".to_string());
            }

            // Execute jar using java
            let run_status = Command::new("java")
                .args(["-jar", "temp_compiled.jar"])
                .status()
                .map_err(|e| format!("Failed to execute Kotlin jar: {}", e))?;

            if !run_status.success() {
                return Err("Kotlin program exited with an error status.".to_string());
            }
        }
        "rust" | "rs" => {
            // Compile using rustc
            let compile_status = Command::new("rustc")
                .args([filename, "-o", "temp_compiled_bin"])
                .status()
                .map_err(|e| format!("Failed to compile Rust source using rustc: {}", e))?;

            if !compile_status.success() {
                return Err("Rust compilation failed.".to_string());
            }

            // Execute binary
            let run_status = Command::new("./temp_compiled_bin")
                .status()
                .map_err(|e| format!("Failed to execute compiled Rust binary: {}", e))?;

            if !run_status.success() {
                return Err("Compiled Rust binary exited with an error status.".to_string());
            }
        }
        "csharp" | "cs" => {
            // Compile using mono-csc or mcs
            let compile_status = Command::new("mcs")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to compile C# source using mcs: {}", e))?;

            if !compile_status.success() {
                return Err("C# compilation failed.".to_string());
            }

            // Execute using mono
            let run_status = Command::new("mono")
                .arg("temp_compiled.exe")
                .status()
                .map_err(|e| format!("Failed to execute C# program with mono: {}", e))?;

            if !run_status.success() {
                return Err("C# program exited with an error status.".to_string());
            }
        }
        "dart" => {
            let status = Command::new("/home/ubuntu/flutter/bin/dart")
                .args(["run", filename])
                .status()
                .map_err(|e| format!("Failed to execute dart run: {}", e))?;
            if !status.success() {
                return Err("Dart program exited with an error status.".to_string());
            }
        }
        "bash" | "sh" => {
            let status = Command::new("bash")
                .arg(filename)
                .status()
                .map_err(|e| format!("Failed to execute bash: {}", e))?;
            if !status.success() {
                return Err("Bash script exited with an error status.".to_string());
            }
        }
        _ => return Err(format!("Cannot run target '{}'", target)),
    }
    Ok(())
}
