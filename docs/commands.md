# Pascalelang CLI Commands Reference

The Pascalelang CLI is built in Rust and provides compilation, in-memory execution, help menus, and version tracking.

## Subcommands

### 1. compile
Transpiles a Pascalelang source file into the selected target language and saves it to a specified output file path.

#### Syntax
```bash
pascalelang compile <source_file.paslang> --target <target_name> --output <output_path>
```

#### Parameters
*   `<source_file.paslang>`: Path to the input Pascalelang file. Required.
*   `-t, --target <target_name>`: The compilation target backend. Options:
    *   `python`
    *   `javascript` / `js`
    *   `typescript` / `ts`
    *   `go`
    *   `php`
    *   `cpp`
    *   `java`
    *   `ruby` / `rb`
    *   `kotlin` / `kt`
    *   `rust` / `rs`
    *   `csharp` / `cs`
    *   `dart`
    *   `bash` / `sh`
    Default is `python`.
*   `-o, --output <output_path>`: The file path where the generated code should be written. If omitted, the compilation prints to the standard output.
*   `-h, --help`: Prints usage details for the compile subcommand.

---

### 2. run
Transpiles a Pascalelang source file to a temporary file, executes it in-memory using the target runtime environment, and cleans up the temporary files upon completion.

#### Syntax
```bash
pascalelang run <source_file.paslang> --target <target_name>
```

#### Parameters
*   `<source_file.paslang>`: Path to the input Pascalelang file. Required.
*   `-t, --target <target_name>`: The target language backend to transpile to and run. Options are identical to the `compile` subcommand. Default is `python`.
*   `-h, --help`: Prints usage details for the run subcommand.

---

### 3. help
Prints a comprehensive list of all command line interface subcommands, descriptions of target options, global keyword definitions, standard library features, and code samples.

#### Syntax
```bash
pascalelang help
```

---

### 4. version
Prints the current version of the Pascalelang compiler along with project credits.

#### Syntax
```bash
pascalelang version
```
