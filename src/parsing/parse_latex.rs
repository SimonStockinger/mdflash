//! Converts LaTeX math into plain Unicode text for the terminal.
//!
//! The converter is a small tokenizer: every `\command` is read as a whole name and then
//! looked up, so commands that share a prefix (`\to` / `\top`, `\sim` / `\simeq`, ...)
//! can never interfere with each other.

/// Returns the byte index of the `$` that closes an inline formula, where `body` is the
/// text right after the opening `$`.
///
/// Follows the Pandoc rules so that prices like "$5 and $10" are not treated as math:
/// the opening `$` must be followed by a non-space character, the closing `$` must be
/// preceded by a non-space character and must not be followed by a digit.
pub fn find_inline_math_end(body: &str) -> Option<usize> {
    if body.is_empty() || body.starts_with(char::is_whitespace) {
        return None;
    }

    for (i, _) in body.match_indices('$') {
        if i == 0 {
            return None;
        }
        let prev = body[..i].chars().next_back()?;
        if prev.is_whitespace() || prev == '\\' {
            continue;
        }
        if body[i + 1..].starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        return Some(i);
    }
    None
}

/// Converts a single LaTeX formula (without the surrounding `$`) into Unicode text.
pub fn convert_latex_symbols(latex: &str) -> String {
    convert_sub_and_superscripts(&convert_commands(latex))
}

/// Replaces every `\command` (including its arguments) with its Unicode equivalent.
fn convert_commands(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;

    while let Some(pos) = rest.find('\\') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos + 1..];

        let name_len = rest
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(rest.len());

        // Control symbols like `\,` `\{` `\\`
        if name_len == 0 {
            let Some(c) = rest.chars().next() else {
                out.push('\\');
                break;
            };
            rest = &rest[c.len_utf8()..];
            match c {
                ',' | ';' | ':' | ' ' => out.push(' '),
                '!' => {}
                '{' | '}' | '$' | '%' | '&' | '#' => out.push(c),
                '|' => out.push('‖'),
                _ => {
                    out.push('\\');
                    out.push(c);
                }
            }
            continue;
        }

        let name = &rest[..name_len];
        rest = &rest[name_len..];
        rest = convert_command(name, rest, &mut out);
    }

    out.push_str(rest);
    out
}

/// Handles a single command whose name has already been consumed.
/// Returns the remaining input after the command's arguments.
fn convert_command<'a>(name: &str, rest: &'a str, out: &mut String) -> &'a str {
    match name {
        "frac" | "dfrac" | "tfrac" => match take_two_args(rest) {
            Some((num, den, after)) => {
                out.push_str(&format!(
                    "({} / {})",
                    convert_commands(num).trim(),
                    convert_commands(den).trim()
                ));
                after
            }
            None => unknown_command(name, rest, out),
        },
        "binom" => match take_two_args(rest) {
            Some((n, k, after)) => {
                out.push_str(&format!(
                    "({} choose {})",
                    convert_commands(n).trim(),
                    convert_commands(k).trim()
                ));
                after
            }
            None => unknown_command(name, rest, out),
        },
        "sqrt" => {
            let (index, rest) = take_optional_arg(rest);
            match take_arg(rest) {
                Some((arg, after)) => {
                    if let Some(index) = index {
                        out.push_str(&convert_sub_and_superscripts(&format!("^{{{index}}}")));
                    }
                    let inner = convert_commands(arg);
                    let inner = inner.trim();
                    if inner.chars().count() == 1 {
                        out.push_str(&format!("√{inner}"));
                    } else {
                        out.push_str(&format!("√({inner})"));
                    }
                    after
                }
                None => unknown_command(name, rest, out),
            }
        }
        "text" | "textbf" | "textit" | "textrm" | "texttt" | "mathrm" | "mathbf" | "mathit"
        | "mathsf" | "mathtt" | "mathcal" | "operatorname" | "boldsymbol" => match take_arg(rest) {
            Some((arg, after)) => {
                out.push_str(&convert_commands(arg));
                after
            }
            None => unknown_command(name, rest, out),
        },
        "mathbb" => match take_arg(rest) {
            Some((arg, after)) => {
                let arg = arg.trim();
                out.push_str(blackboard(arg).unwrap_or(arg));
                after
            }
            None => unknown_command(name, rest, out),
        },
        "pmod" => match take_arg(rest) {
            Some((arg, after)) => {
                out.push_str(&format!(" (mod {})", convert_commands(arg).trim()));
                after
            }
            None => unknown_command(name, rest, out),
        },
        "begin" => convert_environment(rest, out),
        "end" => take_arg(rest).map_or(rest, |(_, after)| after),
        "left" | "right" | "bigl" | "bigr" | "Bigl" | "Bigr" | "big" | "Big" | "bigg" | "Bigg" => {
            // `\left.` is an invisible delimiter
            rest.strip_prefix('.').unwrap_or(rest)
        }
        "displaystyle" | "textstyle" | "limits" | "nolimits" => rest,
        _ => {
            if let Some(mark) = accent(name)
                && let Some((arg, after)) = take_arg(rest)
            {
                let inner = convert_commands(arg);
                for ch in inner.chars().filter(|c| !c.is_whitespace()) {
                    out.push(ch);
                    out.push(mark);
                }
                return after;
            }
            if let Some(symbol) = symbol(name) {
                out.push_str(symbol);
                return rest;
            }
            if MATH_FUNCTIONS.contains(&name) {
                out.push_str(name);
                return rest;
            }
            unknown_command(name, rest, out)
        }
    }
}

fn unknown_command<'a>(name: &str, rest: &'a str, out: &mut String) -> &'a str {
    out.push('\\');
    out.push_str(name);
    rest
}

/// Converts `\begin{env} ... \end{env}`. `rest` starts right after `\begin`.
fn convert_environment<'a>(rest: &'a str, out: &mut String) -> &'a str {
    let Some((env, body)) = take_arg(rest) else {
        out.push_str(r"\begin");
        return rest;
    };

    let end_tag = format!(r"\end{{{env}}}");
    let (content, after) = match body.find(&end_tag) {
        Some(end) => (&body[..end], &body[end + end_tag.len()..]),
        None => (body, ""),
    };

    let (left, right) = match env {
        "pmatrix" => ("(", ")"),
        "bmatrix" | "matrix" => ("[", "]"),
        "vmatrix" => ("|", "|"),
        "Vmatrix" => ("‖", "‖"),
        "Bmatrix" | "cases" => ("{", "}"),
        _ => ("", ""),
    };

    let rows: Vec<String> = content
        .split(r"\\")
        .map(|row| {
            row.split('&')
                .map(|cell| convert_commands(cell).trim().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|row| !row.is_empty())
        .collect();

    out.push_str(format!("{left} {} {right}", rows.join(" ; ")).trim());
    after
}

/// Reads one argument: `{...}`, another `\command`, or a single character.
fn take_arg(input: &str) -> Option<(&str, &str)> {
    let s = input.trim_start();
    let first = s.chars().next()?;

    if first == '{' {
        let close = find_matching_brace(s)?;
        return Some((&s[1..close], &s[close + 1..]));
    }

    if first == '\\' {
        let len = 1 + s[1..]
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(s.len() - 1);
        let len = if len == 1 {
            1 + s[1..].chars().next()?.len_utf8()
        } else {
            len
        };
        return Some((&s[..len], &s[len..]));
    }

    if first == '}' {
        return None;
    }

    let len = first.len_utf8();
    Some((&s[..len], &s[len..]))
}

fn take_two_args(input: &str) -> Option<(&str, &str, &str)> {
    let (first, rest) = take_arg(input)?;
    let (second, rest) = take_arg(rest)?;
    Some((first, second, rest))
}

/// Reads an optional `[...]` argument, e.g. the root index of `\sqrt[3]{x}`.
fn take_optional_arg(input: &str) -> (Option<&str>, &str) {
    let s = input.trim_start();
    if let Some(inner) = s.strip_prefix('[')
        && let Some(close) = inner.find(']')
    {
        return (Some(&inner[..close]), &inner[close + 1..]);
    }
    (None, input)
}

/// Returns the byte index of the brace closing the one at the start of `s`.
pub fn find_matching_brace(s: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (idx, ch) in s.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}

const MATH_FUNCTIONS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "coth", "ln", "log", "lg", "exp", "lim", "liminf", "limsup", "sup", "inf", "max", "min", "det",
    "deg", "dim", "ker", "gcd", "lcm", "arg", "Pr", "hom",
];

fn accent(name: &str) -> Option<char> {
    Some(match name {
        "overline" | "bar" => '\u{0305}',
        "ddot" => '\u{0308}',
        "check" => '\u{030C}',
        "tilde" | "widetilde" => '\u{0303}',
        "vec" | "overrightarrow" => '\u{20D7}',
        "hat" | "widehat" => '\u{0302}',
        "dot" => '\u{0307}',
        "underline" => '\u{0332}',
        _ => return None,
    })
}

fn blackboard(letter: &str) -> Option<&'static str> {
    Some(match letter {
        "R" => "ℝ",
        "N" => "ℕ",
        "Z" => "ℤ",
        "Q" => "ℚ",
        "C" => "ℂ",
        "P" => "ℙ",
        "F" => "𝔽",
        "K" => "𝕂",
        "E" => "𝔼",
        "H" => "ℍ",
        _ => return None,
    })
}

fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        // Dots
        "dots" | "ldots" => "…",
        "cdots" => "⋯",
        "ddots" => "⋱",
        "vdots" => "⋮",

        // Spacing
        "quad" => "   ",
        "qquad" => "      ",

        // Modulo
        "bmod" | "mod" => " mod ",

        // Cryptography operators
        "oplus" => "⊕",
        "otimes" => "⊗",
        "odot" => "⊙",

        // Large operators & calculus
        "sum" => "∑",
        "prod" => "∏",
        "coprod" => "∐",
        "int" => "∫",
        "iint" => "∬",
        "iiint" => "∭",
        "oint" => "∮",
        "bigcup" => "⋃",
        "bigcap" => "⋂",
        "partial" => "∂",
        "nabla" => "∇",
        "infty" => "∞",

        // Logic & arrows
        "iff" | "Longleftrightarrow" => "⟺",
        "implies" | "Longrightarrow" => "⟹",
        "impliedby" | "Longleftarrow" => "⟸",
        "Rightarrow" => "⇒",
        "Leftarrow" => "⇐",
        "Leftrightarrow" => "⇔",
        "longleftrightarrow" => "⟷",
        "leftrightarrow" => "↔",
        "rightarrow" | "to" => "→",
        "longrightarrow" => "⟶",
        "leftarrow" | "gets" => "←",
        "longleftarrow" => "⟵",
        "mapsto" => "↦",
        "uparrow" => "↑",
        "downarrow" => "↓",
        "forall" => "∀",
        "exists" => "∃",
        "nexists" => "∄",
        "land" | "wedge" => "∧",
        "lor" | "vee" => "∨",
        "neg" | "lnot" => "¬",
        "top" => "⊤",
        "bot" => "⊥",
        "vdash" => "⊢",
        "vDash" | "models" => "⊨",
        "qed" | "blacksquare" => "∎",

        // Set theory & relations
        "in" => "∈",
        "notin" => "∉",
        "ni" => "∋",
        "subseteq" => "⊆",
        "supseteq" => "⊇",
        "subsetneq" => "⊊",
        "supsetneq" => "⊋",
        "subset" => "⊂",
        "supset" => "⊃",
        "cup" => "∪",
        "cap" => "∩",
        "setminus" => "∖",
        "emptyset" | "empty" | "varnothing" => "∅",
        "mid" => "∣",
        "nmid" => "∤",

        // Arithmetic & comparison
        "pm" => "±",
        "mp" => "∓",
        "cdot" => "·",
        "times" => "×",
        "div" => "÷",
        "ast" => "∗",
        "star" => "⋆",
        "circ" => "∘",
        "bullet" => "•",
        "leq" | "le" => "≤",
        "geq" | "ge" => "≥",
        "ll" => "≪",
        "gg" => "≫",
        "neq" | "ne" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "sim" => "∼",
        "simeq" => "≃",
        "cong" => "≅",
        "propto" => "∝",
        "parallel" => "∥",
        "perp" => "⟂",

        // Delimiters
        "langle" => "⟨",
        "rangle" => "⟩",
        "lceil" => "⌈",
        "rceil" => "⌉",
        "lfloor" => "⌊",
        "rfloor" => "⌋",
        "lvert" | "rvert" | "vert" => "|",
        "lVert" | "rVert" | "Vert" => "‖",
        "colon" => ":",

        // Misc
        "aleph" => "ℵ",
        "ell" => "ℓ",
        "hbar" => "ℏ",
        "angle" => "∠",
        "triangle" => "△",
        "square" => "□",
        "prime" => "′",

        // Greek letters
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "Gamma" => "Γ",
        "delta" => "δ",
        "Delta" => "Δ",
        "epsilon" | "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "vartheta" => "ϑ",
        "Theta" => "Θ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "Lambda" => "Λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "Xi" => "Ξ",
        "pi" => "π",
        "varpi" => "ϖ",
        "Pi" => "Π",
        "rho" => "ρ",
        "varrho" => "ϱ",
        "sigma" => "σ",
        "varsigma" => "ς",
        "Sigma" => "Σ",
        "tau" => "τ",
        "upsilon" => "υ",
        "Upsilon" => "Υ",
        "phi" => "φ",
        "varphi" => "ϕ",
        "Phi" => "Φ",
        "chi" => "χ",
        "psi" => "ψ",
        "Psi" => "Ψ",
        "omega" => "ω",
        "Omega" => "Ω",

        _ => return None,
    })
}

/// Maps a character to its Unicode super- or subscript form, if one exists.
pub fn map_script_char(c: char, is_super: bool) -> Option<char> {
    if is_super {
        Some(match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            '+' => '⁺',
            '-' => '⁻',
            '=' => '⁼',
            '(' => '⁽',
            ')' => '⁾',
            'a' => 'ᵃ',
            'b' => 'ᵇ',
            'c' => 'ᶜ',
            'd' => 'ᵈ',
            'e' => 'ᵉ',
            'f' => 'ᶠ',
            'g' => 'ᵍ',
            'h' => 'ʰ',
            'i' => 'ⁱ',
            'j' => 'ʲ',
            'k' => 'ᵏ',
            'l' => 'ˡ',
            'm' => 'ᵐ',
            'n' => 'ⁿ',
            'o' => 'ᵒ',
            'p' => 'ᵖ',
            'r' => 'ʳ',
            's' => 'ˢ',
            't' => 'ᵗ',
            'u' => 'ᵘ',
            'v' => 'ᵛ',
            'w' => 'ʷ',
            'x' => 'ˣ',
            'y' => 'ʸ',
            'z' => 'ᶻ',
            'T' => 'ᵀ',
            '′' => '′',
            '∗' | '*' => '*',
            _ => return None,
        })
    } else {
        Some(match c {
            '0' => '₀',
            '1' => '₁',
            '2' => '₂',
            '3' => '₃',
            '4' => '₄',
            '5' => '₅',
            '6' => '₆',
            '7' => '₇',
            '8' => '₈',
            '9' => '₉',
            '+' => '₊',
            '-' => '₋',
            '=' => '₌',
            '(' => '₍',
            ')' => '₎',
            'a' => 'ₐ',
            'e' => 'ₑ',
            'h' => 'ₕ',
            'o' => 'ₒ',
            'x' => 'ₓ',
            'i' => 'ᵢ',
            'j' => 'ⱼ',
            'k' => 'ₖ',
            'l' => 'ₗ',
            'm' => 'ₘ',
            'n' => 'ₙ',
            'p' => 'ₚ',
            'r' => 'ᵣ',
            's' => 'ₛ',
            't' => 'ₜ',
            'u' => 'ᵤ',
            'v' => 'ᵥ',
            _ => return None,
        })
    }
}

/// Converts `x^2`, `a_{n+1}` etc. into Unicode scripts.
/// If a group contains a character without a Unicode script form, the group is kept
/// readable as `_b` or `^(...)` instead of silently dropping the marker.
pub fn convert_sub_and_superscripts(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;

    while let Some(pos) = rest.find(['^', '_']) {
        out.push_str(&rest[..pos]);
        let marker = &rest[pos..pos + 1];
        let is_super = marker == "^";
        let after = &rest[pos + 1..];

        let (group, remaining) = if let Some(braced) = after.strip_prefix('{') {
            match find_matching_brace(after) {
                Some(close) => (&after[1..close], &after[close + 1..]),
                None => (braced, ""),
            }
        } else if let Some(c) = after.chars().next() {
            (&after[..c.len_utf8()], &after[c.len_utf8()..])
        } else {
            out.push_str(marker);
            rest = after;
            break;
        };

        let mapped: Option<String> = group
            .chars()
            .map(|c| map_script_char(c, is_super))
            .collect();
        match mapped {
            Some(s) if !s.is_empty() => out.push_str(&s),
            _ if group.chars().count() == 1 => {
                out.push_str(marker);
                out.push_str(group);
            }
            _ => out.push_str(&format!("{marker}({group})")),
        }
        rest = remaining;
    }

    out.push_str(rest);
    out
}
