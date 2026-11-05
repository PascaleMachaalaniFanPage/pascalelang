export interface PlaygroundTarget {
  id: string;
  name: string;
  icon: string;
  language: string;
  filename: string;
  code: string;
}

export const PASLANG_SOURCE_CODE = `melhem sahar_sahar() {
    # تعريف متغير وثابت ديناميكي
    khayala stays_up = 0;
    nour_el_shams limit = 3;

    # حلقة سهر تكرارية موسيقية
    sahar (stays_up < limit) {
        stays_up = stays_up + 1;
        daqet_galbi("السهر ليلى... نغمة رقم " + stays_up);
    }

    # معالجة استثناءات راقية (جرّب ثم سامح)
    jarrib {
        khayala is_love = akid;
        hobbi_mesh_haky(is_love == akid);
        daqet_galbi("الحب مش حكي، تم إثبات الصدق بنجاح!");
    } samah (drama) {
        daqet_galbi("تم تجاوز وتسامح: " + drama);
    }
}`;

export const PLAYGROUND_TARGETS: PlaygroundTarget[] = [
  {
    id: 'python',
    name: 'Python',
    icon: '🐍',
    language: 'python',
    filename: 'output.py',
    code: `def sahar_sahar():
    stays_up = 0
    limit = 3
    while stays_up < limit:
        stays_up = _add(stays_up, 1)
        print("السهر ليلى... نغمة رقم " + str(stays_up))
    
    try:
        is_love = True
        assert is_love == True, "Love is not just talk!"
        print("الحب مش حكي، تم إثبات الصدق بنجاح!")
    except Exception as drama:
        print("تم تجاوز وتسامح: " + str(drama))

if __name__ == "__main__":
    sahar_sahar()`
  },
  {
    id: 'javascript',
    name: 'JavaScript / Node',
    icon: '🌐',
    language: 'javascript',
    filename: 'output.js',
    code: `function sahar_sahar() {
    let stays_up = 0;
    const limit = 3;
    while (stays_up < limit) {
        stays_up = stays_up + 1;
        console.log("السهر ليلى... نغمة رقم " + stays_up);
    }
    try {
        let is_love = true;
        if (!is_love) throw new Error("Love is not just talk!");
        console.log("الحب مش حكي، تم إثبات الصدق بنجاح!");
    } catch (drama) {
        console.log("تم تجاوز وتسامح: " + drama.message);
    }
}

sahar_sahar();`
  },
  {
    id: 'bash',
    name: 'Bash Shell',
    icon: '🐚',
    language: 'bash',
    filename: 'output.sh',
    code: `#!/bin/bash
_exception=""

sahar_sahar() {
  local stays_up="0"
  local limit="3"
  while _to_bool "$(_lt "$stays_up" "$limit")"; do
    stays_up="$(_add "$stays_up" "1")"
    _daqet_galbi "$(_add "السهر ليلى... نغمة رقم " "$stays_up")"
  done
  while :; do
    local is_love="akid"
    _hobbi_mesh_haky "$(_eq "$is_love" "akid")"
    if [ -n "$_exception" ]; then break; fi
    _daqet_galbi "الحب مش حكي، تم إثبات الصدق بنجاح!"
    break
  done
  if [ -n "$_exception" ]; then
    local drama="$_exception"
    _exception=""
    _daqet_galbi "$(_add "تم تجاوز وتسامح: " "$drama")"
  fi
}

sahar_sahar`
  },
  {
    id: 'rust',
    name: 'Rust',
    icon: '🦀',
    language: 'rust',
    filename: 'output.rs',
    code: `fn sahar_sahar() -> Val {
    let mut stays_up = Val::Int(0);
    let limit = Val::Int(3);
    while (stays_up.clone() < limit.clone()).to_bool() {
        stays_up = stays_up + Val::Int(1);
        daqet_galbi(Val::Str("السهر ليلى... نغمة رقم ".to_string()) + stays_up.clone());
    }
    let try_res = std::panic::catch_unwind(|| {
        let mut is_love = Val::Bool(true);
        _assert(is_love == Val::Bool(true));
        daqet_galbi(Val::Str("الحب مش حكي، تم إثبات الصدق بنجاح!".to_string()));
    });
    if let Err(e) = try_res {
        let drama = Val::Str(extract_error_message(e));
        daqet_galbi(Val::Str("تم تجاوز وتسامح: ".to_string()) + drama);
    }
    Val::Null
}

fn main() {
    sahar_sahar();
}`
  },
  {
    id: 'typescript',
    name: 'TypeScript',
    icon: '📘',
    language: 'typescript',
    filename: 'output.ts',
    code: `function sahar_sahar(): void {
    let stays_up: number = 0;
    const limit: number = 3;
    while (stays_up < limit) {
        stays_up += 1;
        console.log(\`السهر ليلى... نغمة رقم \${stays_up}\`);
    }
    try {
        const is_love: boolean = true;
        if (!is_love) throw new Error("Love is not just talk!");
        console.log("الحب مش حكي، تم إثبات الصدق بنجاح!");
    } catch (drama: any) {
        console.log("تم تجاوز وتسامح: " + drama?.message);
    }
}

sahar_sahar();`
  },
  {
    id: 'go',
    name: 'Go',
    icon: '🐹',
    language: 'go',
    filename: 'output.go',
    code: `package main

import (
    "fmt"
)

func sahar_sahar() {
    stays_up := 0
    limit := 3
    for stays_up < limit {
        stays_up++
        fmt.Printf("السهر ليلى... نغمة رقم %d\\n", stays_up)
    }
    func() {
        defer func() {
            if r := recover(); r != nil {
                fmt.Printf("تم تجاوز وتسامح: %v\\n", r)
            }
        }()
        is_love := true
        if !is_love {
            panic("Love is not just talk!")
        }
        fmt.Println("الحب مش حكي، تم إثبات الصدق بنجاح!")
    }()
}

func main() {
    sahar_sahar()
}`
  }
];
