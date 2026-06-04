# 🎤 Pascalelang (`.paslang`)

Welcome to **Pascalelang**! 🌟 A unique, high-level transpiled programming language inspired by the career, music, and elegance of the legendary Lebanese pop diva **Pascale Machaalani** 🎤✨. 

Pascalelang transpiles `.paslang` source code into clean, working code in **13 target languages**:
*   Python 3 🐍
*   JavaScript (Node.js) 🌐
*   TypeScript 📘
*   Go 🐹
*   PHP 🐘
*   C++20 🛡️
*   Java ☕
*   Ruby 💎
*   Kotlin 🚀
*   Rust 🦀
*   C# (Mono) 💻
*   Dart 🎯
*   Bash 🐚

GitHub Repository: [mi4874270/pascalelang](https://github.com/mi4874270/pascalelang) 📁

---

## 🚀 Key Features
*   **Transpile to 13 Targets**: Write once in Pascalelang, compile and run in Python, JS, TS, Go, PHP, C++, Java, Ruby, Kotlin, Rust, C#, Dart, or Bash! 🌐
*   **Dynamic Duck-Typing**: Seamlessly handles numbers, strings, arrays, booleans, and nulls dynamically, even on statically typed targets like Java, C++, Rust, and C#. 🛡️
*   **Melodious Syntax**: Core keywords inspired by Pascale's signature hits like *Sahar Sahar*, *Nour El Shams*, and *Khayala*. 🎶
*   **Classy Exception Handling**: Catch runtime errors gracefully using `jarrib` and `samah` blocks (meaning *try* and *forgive/catch*). 💖
*   **No external tools for Bash**: The Bash code generator transpiles arithmetic, rounding, string parsing, and arrays using shell built-in structures and `echo`/`printf` only! 🐚

---

## ⚙️ Installation & Setup

Ensure you have Rust and Cargo installed. Then compile the CLI using:
```bash
cargo build --release
```
The compiled executable will be available at `./target/release/pascalelang`.

---

## 📖 Command Usage

The CLI supports the following subcommands:

### 1. Run (Compile & Execute In-Memory)
Compiles a `.paslang` source file and runs it immediately using the target language's runner.
```bash
# Runs using Python 3 (default target)
pascalelang run examples/comprehensive_test.paslang

# Runs using JavaScript (Node.js)
pascalelang run examples/comprehensive_test.paslang --target js

# Runs using Bash script
pascalelang run examples/comprehensive_test.paslang --target bash
```

### 2. Compile (Transpile to Source File)
Transpiles a `.paslang` source file to the specified target language and saves it to a file.
```bash
pascalelang compile examples/comprehensive_test.paslang --target rust --output output.rs
```

### 3. Help Screen
Show detailed language keywords and global command descriptions.
```bash
pascalelang help
```

---

## 🎶 Pascalelang Syntax & Keywords

The language maps standard structures to Arabic terms inspired by Pascale's hits:

| Keyword | Mapping | Description |
| :--- | :--- | :--- |
| **`sahar_sahar`** | Main entrypoint | Named after her 1991 breakthrough debut album *Sahar Sahar* 🌅. |
| **`khayala`** | Mutable Variable | Named after her 2001 hit *Khayala* (representing dynamic variables) 🐴. |
| **`nour_el_shams`** | Immutable Constant | Named after her signature song *Nour El Shams* (representing constants) ☀️. |
| **`melhem`** | Function declaration | Named after her composer and musical arranger **Melhem Abou Chedid** 🎹. |
| **`tazakar`** | Return statement | Named after her song *Tazakar* ("Remember") 💭. |
| **`iza`** / **`walla_iza`** | `if` / `else if` | Conditional branching structure 🧭. |
| **`illa`** | `else` | Fallback branch structure 🔄. |
| **`sahar`** | `while` loop | Represents staying up late (looping) 🌙. |
| **`khalas`** / **`kammel`** | `break` / `continue` | Meaning "finish" and "continue" respectively 🚦. |
| **`daqet_galbi`** | Print / Output | Named after her hit song *Daqet Galbi* ("My Heartbeat") 💓. |
| **`hobbi_mesh_haky`**| Assert | Meaning "Love is not just talk" (evaluates a boolean expression) 💬. |
| **`sarkha`** | Throw Exception | Meaning "Scream" (raises a runtime exception) 🗣️. |
| **`jarrib`** / **`samah`** | `try` / `catch` | Represents "Try" and "Forgive/Handle" (classy error handling) 🤝. |
| **`akid`** / **`kizb`** | `true` / `false` | Represents booleans ("absolutely" and "a lie") ✅ / ❌. |
| **`fadi`** | `null` | Represents null/empty value ("empty") 🕳️. |

---

## 📚 Standard Library Modules

Pascalelang includes two core libraries:
*   **`abou_chedid`** (Math Operations):
    *   `abou_chedid.mutlaq(val)`: Returns the absolute value.
    *   `abou_chedid.sada(val)`: Rounds to the nearest integer.
    *   `abou_chedid.irtijali()`: Generates a random float between `0.0` and `1.0`.
*   **`haky`** (String Operations):
    *   `haky.tul(str)`: Returns the length of the string.
    *   `haky.taqseem(str, delimiter)`: Splits a string into an array.
    *   `haky.damj(arr)`: Joins an array of strings together.

---

## 📄 License
Licensed under the Apache License, Version 2.0. See the `LICENSE` file for details.
