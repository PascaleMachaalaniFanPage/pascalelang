# Pascalelang Syntax and Keyword Reference

This document provides documentation for Pascalelang keywords, structures, and standard libraries.

## 1. Syntax and Keywords

### sahar_sahar
The program main entry point. Code execution starts inside this function block.
```paslang
melhem sahar_sahar() {
    daqet_galbi("Hello World");
}
```

### khayala
Declares a mutable variable.
```paslang
khayala counter = 0;
counter = counter + 1;
```

### nour_el_shams
Declares an immutable constant. Reassigning to constants will cause compilation or translation errors.
```paslang
nour_el_shams pi = 3.14159;
```

### melhem
Declares a user-defined function.
```paslang
melhem print_sum(a, b) {
    daqet_galbi(a + b);
}
```

### tazakar
Specifies the return value of a function and exits function execution.
```paslang
melhem get_greet() {
    tazakar "Welcome";
}
```

### iza / walla_iza / illa
Conditional branching structures (if, else if, else).
```paslang
iza (status == akid) {
    daqet_galbi("True");
} walla_iza (status == kizb) {
    daqet_galbi("False");
} illa {
    daqet_galbi("Null");
}
```

### sahar
A loop structure (while) that executes its body block repeatedly as long as the condition remains true.
```paslang
khayala x = 0;
sahar (x < 5) {
    x = x + 1;
}
```

### khalas / kammel
Control statements used inside loop bodies to exit the loop (break) or jump to the next iteration (continue) respectively.
```paslang
sahar (akid) {
    khalas;
}
```

### daqet_galbi
Prints values to the standard output.
```paslang
daqet_galbi("Output message");
```

### hobbi_mesh_haky
Asserts that a boolean expression is true. If the expression evaluates to false, it triggers an assertion error.
```paslang
hobbi_mesh_haky(status == akid);
```

### sarkha
Raises/throws a runtime exception with a custom message.
```paslang
sarkha("An unexpected error occurred");
```

### jarrib / samah
A try-catch block to handle runtime exceptions gracefully.
```paslang
jarrib {
    sarkha("Exception raised");
} samah (err) {
    daqet_galbi("Error caught: " + err);
}
```

### akid / kizb
Literal boolean values representing true (akid) and false (kizb).
```paslang
khayala check = akid;
```

### fadi
Literal representing a null or empty state.
```paslang
khayala pointer = fadi;
```

---

## 2. Standard Library Modules

### abou_chedid (Math Library)

*   `abou_chedid.mutlaq(value)`: Computes and returns the absolute value of the number.
*   `abou_chedid.sada(value)`: Rounds the float value to the nearest integer.
*   `abou_chedid.irtijali()`: Returns a random floating-point number between 0.0 and 1.0.

### haky (String Library)

*   `haky.tul(text)`: Returns the integer length of the string.
*   `haky.taqseem(text, delimiter)`: Splits a string into an array of strings based on the delimiter.
*   `haky.damj(array)`: Concatenates an array of strings into a single string.
