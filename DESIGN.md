# Pascalelang (`.paslang`) - Language Design Specification

**Pascalelang** is a transpiled, high-level programming language inspired by the life, career, and discography of the elegant Lebanese diva **Pascale Machaalani**. It compiles to clean, standard target languages like **Python** and **JavaScript**, enabling developers to write elegant code without the drama.

---

## 1. Syntax Paradigm & Core Philosophy

Like Pascale's classic hits and her respectful adaptation of Arabic musical heritage (such as her remakes of Sabah and Wadih El Safi), **Pascalelang** prioritizes:
1. **Class and Elegance**: Readable, aesthetic syntax with minimal boilerplate.
2. **No Media Drama**: Clean error handling and predictable operations.
3. **Rhythmic Flow**: Syntax patterns that flow like a composition by her husband and long-time collaborator, Melhem Abou Chedid.

---

## 2. Keywords and Mapping Table

Here is the definitive mapping of Pascalelang keywords to Python and JavaScript concepts:

| Pascalelang Keyword | Conceptual Mapping | Target: Python | Target: JavaScript | Background & Cultural Reference |
|:---|:---|:---|:---|:---|
| `sahar_sahar` | Entry Point / Main Function | `def main():` or module-level execution | `function main()` or entry script | Named after her 1991 breakthrough debut album *Sahar Sahar* (written by Abdel Rahman el-Abnoudi). This starts the lifetime of the program. |
| `khayala` | Mutable Variable Declaration | Variable assignment (`x = value`) | `let` | Named after her iconic 2001 track *Khayala* (The Rider/Horseman), representing movement, freedom, and dynamic change. |
| `nour_el_shams` | Constant Variable Declaration | Uppercase constant (`X = value`) | `const` | Named after her smash hit *Nour El Shams* (Light of the Sun, 1999), representing an eternal, unchanging light. |
| `melhem` | Function Declaration | `def` | `function` | Named after **Melhem Abou Chedid**, her talented husband, composer, and musical director. Functions compile and structure the logic of the code. |
| `tazakar` | Return Statement | `return` | `return` | Named after her hit song *Tazakar* ("Remember") – returning a value to the caller to be remembered and reused. |
| `iza` | Conditional If | `if` | `if` | Standard Arabic for "if". |
| `walla_iza` | Conditional Else If | `elif` | `else if` | Arabic for "or if". |
| `illa` | Conditional Else | `else` | `else` | Arabic for "otherwise" / "else". |
| `sahar` | Loop Construct | `while` | `while` | *Sahar* means staying up late into the night. It runs a block of code as long as the condition holds. |
| `khalas` | Break Statement | `break` | `break` | Arabic for "finished" / "done". Instantly terminates the loop. |
| `kammel` | Continue Statement | `continue` | `continue` | Arabic for "continue" / "keep going". |
| `daqet_galbi` | Output / Print Function | `print()` | `console.log()` | Named after her hit song *Daqet Galbi* ("My Heartbeat"), representing outputs that show the heartbeat and life of the program. |
| `hobbi_mesh_haky` | Assertion Statement | `assert` | `console.assert()` / custom assert | Named after her 2017 studio album *Hobbi Mesh Haky* ("My Love is Not Just Talk"). Asserts that a condition must be true. |
| `sarkha` | Throw / Raise Exception | `raise Exception(...)` | `throw new Error(...)` | Arabic for "scream/outcry" – raising an alarm when something goes wrong. |
| `jarrib` | Try Block | `try` | `try` | Arabic for "try". |
| `samah` | Catch / Except Block | `except` | `catch` | Arabic for "forgive / excuse" – gracefully catching and handling an error. |
| `akid` | Boolean True | `True` | `true` | Arabic for "sure / absolutely". |
| `kizb` | Boolean False | `False` | `false` | Arabic for "lie / false". |
| `fadi` | Null / None Value | `None` | `null` | Arabic for "empty / void". |

---

## 3. Data Types & Literals

Pascalelang features standard basic data types wrapped in musical terminology:

- **`Haky` (Strings)**: Text enclosed in double quotes.
  - Example: `khayala lyric = "Nour El Shams"`
- **`Naghma` (Floats/Numbers)**: Numerical values representing frequency/notes.
  - Example: `khayala pitch = 440.0`
- **`Iqa'a` (Integers)**: Integer values representing beats/rhythms.
  - Example: `khayala tempo = 120`
- **`Daf` (Arrays/Lists)**: An ordered collection, named after the classical Arabic frame drum.
  - Example: `khayala tracks = ["Sahar Sahar", "Khayala", "Nour El Shams"]`

---

## 4. Standard Libraries

### `abou_chedid` (Math Library)
Named in honor of Melhem Abou Chedid, providing structural computations:
- `abou_chedid.mutlaq(x)`: Absolute value (Python `abs(x)`, JS `Math.abs(x)`).
- `abou_chedid.sada(x)`: Echo/Round (Python `round(x)`, JS `Math.round(x)`).
- `abou_chedid.irtijali()`: Random float between 0 and 1 representing improvisation (Python `random.random()`, JS `Math.random()`).

### `haky` (String Operations Library)
- `haky.tul(s)`: String length (Python `len(s)`, JS `s.length`).
- `haky.taqseem(s, separator)`: Splits a string (Python `s.split(separator)`, JS `s.split(separator)`).
- `haky.damj(list_of_strings)`: Joins strings (Python `"".join()`, JS `array.join("")`).

---

## 5. Sample Pascalelang Programs

### Program 1: The Classic Greeting (Hello World)
```paslang
melhem sahar_sahar() {
    daqet_galbi("Welcome to the elegant world of Pascale Machaalani!");
}
```

### Program 2: Love Assertion (Assuring True Love)
```paslang
melhem check_love(is_true_love) {
    # If it is true love, it's not just talk!
    jarrib {
        hobbi_mesh_haky(is_true_love == akid);
        daqet_galbi("This is authentic love, classy and pure.");
    } samah (error) {
        sarkha("Drama detected! Real love is not just haky.");
    }
}

melhem sahar_sahar() {
    check_love(akid); // Passes beautifully!
    check_love(kizb); // Raises sarkha error!
}
```

### Program 3: A Classic Night Loop
```paslang
melhem sahar_sahar() {
    khayala hours_stayed_up = 0;
    nour_el_shams max_hours = 5;

    sahar (hours_stayed_up < max_hours) {
        hours_stayed_up = hours_stayed_up + 1;
        daqet_galbi("Staying up late... Sahar Sahar hour number " + hours_stayed_up);
    }
    
    daqet_galbi("The sun rises! Nour El Shams has come.");
}
```

---

## 6. Transpiler Roadmap & Execution Strategy

1. **Tokenizer**: Scans `.paslang` files, recognizes keywords, string literals, and identifiers.
2. **Parser**: Generates an Abstract Syntax Tree (AST).
3. **Code Generator**: Converts the AST into clean Python (`.py`) or JavaScript (`.js`) code.
4. **CLI Executable**:
   - `paslang compile <file>.paslang --target=python`
   - `paslang compile <file>.paslang --target=javascript`
   - `paslang run <file>.paslang` (executes instantly using target runner).
