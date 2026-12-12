use mdflash::parsing::parse_latex::convert_latex_symbols;

fn m(latex: &str) -> String {
    convert_latex_symbols(latex)
}

#[test]
fn prefix_sharing_commands_do_not_clash() {
    assert_eq!(m(r"a \rightarrow b"), "a → b");
    assert_eq!(m(r"a \leftarrow b"), "a ← b");
    assert_eq!(m(r"\leftrightarrow"), "↔");
    assert_eq!(m(r"\to \top"), "→ ⊤");
    assert_eq!(m(r"A \supseteq B \supset C"), "A ⊇ B ⊃ C");
    assert_eq!(m(r"\sup S"), "sup S");
    assert_eq!(m(r"a \sim b \simeq c"), "a ∼ b ≃ c");
    assert_eq!(m(r"\in \int \infty \inf"), "∈ ∫ ∞ inf");
    assert_eq!(m(r"\dot x \dots \cdot \cdots"), "x\u{0307} … · ⋯");
}

#[test]
fn delimiters() {
    assert_eq!(m(r"\left( x \right)"), "( x )");
    assert_eq!(m(r"\left. f \right|"), " f |");
    assert_eq!(m(r"\{1, 2\}"), "{1, 2}");
}

#[test]
fn fractions_binomials_roots() {
    assert_eq!(m(r"\frac{p}{q}"), "(p / q)");
    assert_eq!(m(r"\frac{n(n+1)}{2}"), "(n(n+1) / 2)");
    assert_eq!(m(r"\frac{\alpha}{\beta}"), "(α / β)");
    assert_eq!(m(r"\frac12"), "(1 / 2)");
    assert_eq!(m(r"\binom{n}{k}"), "(n choose k)");
    assert_eq!(m(r"\sqrt{2}"), "√2");
    assert_eq!(m(r"\sqrt{x+1}"), "√(x+1)");
    assert_eq!(m(r"\sqrt[3]{x}"), "³√x");
}

#[test]
fn accents() {
    assert_eq!(m(r"\hat{x}"), "x\u{0302}");
    assert_eq!(m(r"\vec v"), "v\u{20D7}");
    assert_eq!(m(r"\overline{AB}"), "A\u{0305}B\u{0305}");
    assert_eq!(m(r"\bar{\alpha}"), "α\u{0305}");
}

#[test]
fn number_sets_and_text() {
    assert_eq!(m(r"\mathbb{R} \mathbb Z"), "ℝ ℤ");
    assert_eq!(m(r"\text{if } x"), "if  x");
    assert_eq!(m(r"\mathbf{v}"), "v");
}

#[test]
fn modulo() {
    assert_eq!(m(r"a \equiv b \pmod{n}"), "a ≡ b  (mod n)");
    assert_eq!(m(r"a \bmod n"), "a  mod  n");
}

#[test]
fn scripts() {
    assert_eq!(m("x^2 + a_{n+1}"), "x² + aₙ₊₁");
    assert_eq!(m("x_b"), "x_b");
    assert_eq!(m("y^q"), "y^q");
    assert_eq!(m(r"\sum_{i=1}^{n} i"), "∑ᵢ₌₁ⁿ i");
    assert_eq!(m(r"x_{\alpha\beta}"), "x_(αβ)");
    assert_eq!(m("A^T"), "Aᵀ");
}

#[test]
fn environments() {
    assert_eq!(
        m(r"\begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}"),
        "( 1, 2 ; 3, 4 )"
    );
    assert_eq!(m(r"\begin{bmatrix} a \\ b \end{bmatrix}"), "[ a ; b ]");
}

#[test]
fn unknown_commands_are_kept() {
    assert_eq!(m(r"\foo x"), r"\foo x");
}

#[test]
fn test_deck_formulas() {
    assert_eq!(
        m(r"\forall \epsilon > 0 \ \exists \delta > 0"),
        "∀ ε > 0  ∃ δ > 0"
    );
    assert_eq!(
        m(r"\overline{A \cup B} = \overline{A} \cap \overline{B}"),
        "A\u{0305}∪\u{0305}B\u{0305} = A\u{0305} ∩ B\u{0305}"
    );
    assert_eq!(m(r"\sqrt{2} \notin \mathbb{Q} \quad \qed"), "√2 ∉ ℚ     ∎");
}
