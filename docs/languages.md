# Target Languages Documentation

Pascalelang compiles down to 13 different execution targets. This document describes the execution and integration details for each language backend.

## 1. Python (python)
*   **Target Engine**: Python 3.x
*   **Execution Command**: `python3 <filename>`
*   **Type Strategy**: Native dynamic types. Floating-point division and exception checks are wrapped in lightweight helper functions.

## 2. JavaScript (javascript / js)
*   **Target Engine**: Node.js
*   **Execution Command**: `node <filename>`
*   **Type Strategy**: Native dynamic variables. All variables are transpiled with the JavaScript `let` keyword.

## 3. TypeScript (typescript / ts)
*   **Target Engine**: ts-node / Node.js
*   **Execution Command**: `ts-node <filename>`
*   **Type Strategy**: Variables and arguments are explicitly typed as `any` to disable strict compile-time checks, ensuring the dynamic runtime characteristics of Pascalelang.

## 4. Go (go)
*   **Target Engine**: Go 1.18+
*   **Execution Command**: `go run <filename>`
*   **Type Strategy**: Variables are typed as `interface{}`. The compiler embeds runtime functions (`_add`, `_sub`, `_index`, `toBool`, etc.) to dynamically check types, parse interfaces to numbers or strings, and perform dynamic addition and array indexing.

## 5. PHP (php)
*   **Target Engine**: PHP 7.x / 8.x CLI
*   **Execution Command**: `php -f <filename>`
*   **Type Strategy**: Native PHP dynamically typed variables (prefixed with $). Overrides standard arithmetic checks to support PHP string concatenation or additions cleanly.

## 6. C++ (cpp)
*   **Target Engine**: g++ (requires C++20 support for `std::any` and `std::format`)
*   **Execution Command**: `g++ -std=c++20 <filename> -o temp_compiled_bin && ./temp_compiled_bin`
*   **Type Strategy**: Implemented using `std::any`. Values are wrapped in custom cast wrappers. Standard math operations perform runtime unboxing checks.

## 7. Java (java)
*   **Target Engine**: OpenJDK / Oracle JDK 11+
*   **Execution Command**: `javac <filename> && java <classname>`
*   **Type Strategy**: Emulates dynamic variables using `java.lang.Object`. Mathematical evaluations are wrapped in a static helper class. Exceptions inside block scopes are evaluated within qualified anonymous classes to satisfy Java compiler unreachable checks.

## 8. Ruby (ruby / rb)
*   **Target Engine**: Ruby Interpreter
*   **Execution Command**: `ruby <filename>`
*   **Type Strategy**: Native dynamic typing. Exception handling maps to `begin ... rescue StandardError => err` blocks. Scoped helpers coercively convert objects to floats, strings, and booleans.

## 9. Kotlin (kotlin / kt)
*   **Target Engine**: Kotlin compiler / JRE
*   **Execution Command**: `kotlinc <filename> -include-runtime -d temp_compiled.jar && java -jar temp_compiled.jar`
*   **Type Strategy**: Translates code variables to nullable Kotlin `Any?` values. Runtime library calculations are wrapped inside Kotlin static functions, with scoped lambdas managing try-catch blocks.

## 10. Rust (rust / rs)
*   **Target Engine**: Rust Compiler (rustc)
*   **Execution Command**: `rustc <filename> -o temp_compiled_bin && ./temp_compiled_bin`
*   **Type Strategy**: Uses a custom `Val` enum (representing integer, float, string, boolean, array, and null variants) with implemented traits for arithmetic and logical operations. Panic unwinding handles exception propagation.

## 11. C# (csharp / cs)
*   **Target Engine**: Mono Compiler (mcs) and Mono Runtime (mono)
*   **Execution Command**: `mcs <filename> && mono temp_compiled.exe`
*   **Type Strategy**: Variables are typed as `object`. Operates static wrapper methods in a generated compiler class `temp_compiled` to resolve operations on objects. Exception blocks translate to standard try-catch blocks.

## 12. Dart (dart)
*   **Target Engine**: Dart VM
*   **Execution Command**: `dart run <filename>`
*   **Type Strategy**: Uses Dart native `dynamic` types. Standard math, strings, logic, and exception controls are compiled to top-level helper functions and standard try-catch wrappers.

## 13. Bash (bash / sh)
*   **Target Engine**: Bash shell
*   **Execution Command**: `bash <filename>`
*   **Type Strategy**: Compiles strictly to POSIX/Bash-compatible shell scripts. Standard printing and console outputs only call `echo` and `printf` commands. Mathematical operations and array parameters are handled by custom helper functions. Uncaught exceptions trigger statement-level propagation checks and terminate with an exit status code of 1.
