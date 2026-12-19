//! Texto na linguagem (resposta 54.A): `+` concatena textos, texto com número é erro, e as
//! funções `upper`, `lower`, `strip`, `replace`, `startswith`, `endswith`, `contains` e
//! `str2double`. Oráculos: a biblioteca padrão do Rust (caixa Unicode, `str::replace`,
//! `str::trim`, `f64::parse`) e identidades.

use chimalab_runtime::{Interpretador, Obj, Value};
use proptest::prelude::*;

fn roda(src: &str) -> Interpretador {
    let mut it = Interpretador::new();
    let r = it.executa(src);
    assert!(r.erro.is_none(), "{src:?}: {}", r.erro.unwrap());
    it
}

fn console(src: &str) -> String {
    let mut it = Interpretador::new();
    let r = it.executa(src);
    assert!(r.erro.is_none(), "{src:?}: {}", r.erro.unwrap());
    r.texto()
}

fn erro(src: &str) -> (String, String) {
    let mut it = Interpretador::new();
    let e = it
        .executa(src)
        .erro
        .unwrap_or_else(|| panic!("{src:?} deveria falhar"));
    (e.id, e.mensagem)
}

/// Valor de `ans` como texto (com a forma conferida: uma linha).
fn texto(src: &str) -> String {
    match roda(src).variavel("ans") {
        Some(Obj::Array(Value::Char(a))) => {
            let d = a.dims();
            assert!(
                d.len() == 2 && (d[0] == 1 || a.numel() == 0),
                "{src:?}: forma {d:?}"
            );
            a.as_slice().iter().collect()
        }
        outro => panic!("{src:?}: {outro:?}"),
    }
}

fn logico(src: &str) -> bool {
    match roda(src).variavel("ans") {
        Some(Obj::Array(Value::Logical(a))) if a.numel() == 1 => a.as_slice()[0],
        outro => panic!("{src:?}: {outro:?}"),
    }
}

fn numero(src: &str) -> f64 {
    match roda(src).variavel("ans") {
        Some(Obj::Array(v @ Value::Double(_))) if v.numel() == 1 => v.to_f64s().unwrap()[0],
        outro => panic!("{src:?}: {outro:?}"),
    }
}

/// Literal de texto da linguagem para `s` (escapes do §1 para aspas, barra e controles).
fn lit(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            '\r' => o.push_str("\\r"),
            c if c.is_control() => o.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// F010 CA1 (54.A): `+` entre dois textos concatena, com `+=` também; aspas simples e duplas dão o
/// mesmo texto; vazios são neutros.
#[test]
fn f010_ca1_mais_concatena_textos() {
    // O exemplo do catálogo: `"a" + "b" == "ab"` (comparação elemento a elemento).
    assert!(logico("all(\"a\" + \"b\" == \"ab\")"));
    assert_eq!(texto("\"ab\" + \"cd\""), "abcd");
    assert_eq!(texto("'x' + \"y\""), "xy");
    assert_eq!(texto("s = \"a\"; s += \"bc\"; s += \"\"; ans = s"), "abc");
    assert_eq!(texto("\"\" + \"\""), "");
    assert_eq!(texto("'' + \"z\""), "z");
    assert_eq!(texto("\"ação\" + \"→\""), "ação→");
    assert_eq!(texto("\"a\" + \"b\" + \"c\""), "abc");
    assert_eq!(console("x = \"ab\" + \"cd\""), "x = \"abcd\"");
    // Os outros operadores continuam com os códigos (só `+` mudou).
    assert_eq!(numero("\"b\" - \"a\""), 1.0);
    assert_eq!(numero("double(\"a\") + 1"), 98.0);
}

/// (54.A) texto com número, lógico ou inteiro é erro com a sugestão de converter, nos dois
/// lados do `+`; matriz de caracteres não se concatena com `+`.
#[test]
fn texto_com_numero_e_erro() {
    for src in [
        "\"a\" + 1",
        "1 + \"a\"",
        "\"a\" + true",
        "int8(1) + \"a\"",
        "\"a\" + [1 2]",
        "\"a\" + 2i",
        "s = \"a\"; s += 1",
    ] {
        let (id, m) = erro(src);
        assert_eq!(id, "chimalab:runtime:classesIncompativeis", "{src}");
        assert!(m.contains("double(") && m.contains("f\""), "{src}: {m}");
    }
    let (_, m) = erro("\"a\" + true");
    assert!(m.contains("logical"), "{m}");
    for src in [
        "[\"ab\"; \"cd\"] + \"x\"",
        "\"x\" + [\"ab\"; \"cd\"]",
        "\"x\" + char(zeros(2, 1) + 65)",
    ] {
        let (id, m) = erro(src);
        assert_eq!(id, "chimalab:runtime:dimensoesIncompativeis", "{src}");
        assert!(m.contains("[a b]"), "{src}: {m}");
    }
    // Qualquer vazio de caracteres (0×1, 2×0) conta como texto vazio.
    assert_eq!(texto("\"x\" + char(zeros(0, 1))"), "x");
    assert_eq!(texto("char(zeros(2, 0)) + \"y\""), "y");
    // Função com texto continua sendo o erro de função.
    let (id, _) = erro("f = x -> x; f + \"a\"");
    assert_eq!(id, "chimalab:execucao:funcaoComoValor");
}

/// O texto vazio aparece como `""`; outros vazios de caractere mostram a forma.
#[test]
fn texto_vazio_exibe_aspas() {
    assert_eq!(console("x = \"\""), "x = \"\"");
    assert_eq!(console("x = ''"), "x = \"\"");
    assert_eq!(console("strip(\"  \")"), "ans = \"\"");
    assert_eq!(console("char(zeros(0, 3))"), "ans = [] (0×3 char)");
    assert_eq!(console("char(zeros(2, 0))"), "ans = [] (2×0 char)");
    assert_eq!(console("zeros(1, 0)"), "ans = [] (1×0)");
}

/// (54.A) caixa pelas regras do Unicode, inclusive as que mudam o tamanho.
#[test]
fn upper_lower() {
    assert_eq!(texto("upper(\"ação ß 1\")"), "AÇÃO SS 1");
    assert_eq!(texto("lower(\"ÁÉÍ ÇÃ Σ\")"), "áéí çã σ");
    // Sigma final pelas regras de contexto do Unicode.
    assert_eq!(texto("lower(\"ΟΔΟΣ Σ\")"), "οδος σ");
    assert_eq!(texto("upper(\"\")"), "");
    assert_eq!(texto("lower('')"), "");
    assert_eq!(texto("upper(\"já MAIÚSCULO\")"), "JÁ MAIÚSCULO");
    // `upper("ß")` tem dois caracteres.
    assert_eq!(numero("numel(upper(\"ß\"))"), 2.0);
}

/// (54.A) `strip` tira espaço, tabulação e quebras das duas pontas, e só delas.
#[test]
fn strip_pontas() {
    assert_eq!(texto("strip(\"  a b \\t\\n\")"), "a b");
    assert_eq!(texto("strip(\"\\r\\n x\")"), "x");
    assert_eq!(texto("strip(\"x\")"), "x");
    assert_eq!(texto("strip(\"\")"), "");
    assert_eq!(texto("strip(\" \\t \")"), "");
    assert_eq!(texto("strip(\"\\u{a0}y\\u{3000}\")"), "y");
}

/// (54.A) `replace` troca todas as ocorrências, da esquerda, sem sobreposição.
#[test]
fn replace_todas() {
    assert_eq!(texto("replace(\"banana\", \"an\", \"o\")"), "booa");
    assert_eq!(texto("replace(\"aaa\", \"aa\", \"b\")"), "ba");
    assert_eq!(texto("replace(\"aaa\", \"a\", \"aa\")"), "aaaaaa");
    assert_eq!(texto("replace(\"abc\", \"x\", \"y\")"), "abc");
    assert_eq!(texto("replace(\"abc\", \"abc\", \"\")"), "");
    assert_eq!(texto("replace(\"\", \"a\", \"b\")"), "");
    assert_eq!(texto("replace(\"ab\", \"abc\", \"x\")"), "ab");
    assert_eq!(texto("replace(\"ação\", \"ç\", \"c\")"), "acão");
    assert_eq!(texto("replace(\"xax\", \"x\", \"\")"), "a");
}

/// (54.A) prefixo, sufixo e busca; o texto vazio está em todo texto.
#[test]
fn startswith_endswith_contains() {
    assert!(logico("startswith(\"abc\", \"ab\")"));
    assert!(!logico("startswith(\"abc\", \"bc\")"));
    assert!(logico("endswith(\"abc\", \"bc\")"));
    assert!(!logico("endswith(\"abc\", \"ab\")"));
    assert!(logico("contains(\"abc\", \"b\")"));
    assert!(!logico("contains(\"abc\", \"d\")"));
    assert!(logico("contains(\"abc\", \"abc\")"));
    assert!(!logico("contains(\"ab\", \"abc\")"));
    assert!(!logico("startswith(\"ab\", \"abc\")"));
    assert!(!logico("endswith(\"ab\", \"abc\")"));
    for f in ["startswith", "endswith", "contains"] {
        assert!(logico(&format!("{f}(\"abc\", \"\")")), "{f}");
        assert!(logico(&format!("{f}(\"\", \"\")")), "{f}");
        assert!(!logico(&format!("{f}(\"\", \"a\")")), "{f}");
    }
    // Servem de condição.
    assert_eq!(
        console("if contains(\"rotor\", \"to\"):\n    disp(\"sim\")\n"),
        "sim"
    );
}

/// F010 CA3 (54.A): `str2double` lê decimais, infinitos e NaN; o que não é número dá NaN.
#[test]
fn f010_ca3_str2double_le_numeros_e_da_nan() {
    let casos: &[(&str, f64)] = &[
        ("42", 42.0),
        (" -1.5e3 ", -1500.0),
        ("+2.5", 2.5),
        (".5", 0.5),
        ("5.", 5.0),
        ("1E-2", 0.01),
        ("Inf", f64::INFINITY),
        ("-inf", f64::NEG_INFINITY),
        ("+Infinity", f64::INFINITY),
        ("\\t7\\n", 7.0),
        ("-0", -0.0),
        ("1e400", f64::INFINITY),
        ("1e-400", 0.0),
        ("4.9e-324", 4.9e-324),
        ("1.7976931348623157e308", f64::MAX),
    ];
    for &(s, v) in casos {
        let r = numero(&format!("str2double(\"{s}\")"));
        assert_eq!(r.to_bits(), v.to_bits(), "{s:?}: {r}");
    }
    // O exemplo do catálogo, com aspas simples.
    assert!(numero("str2double('x')").is_nan());
    assert!(numero("str2double(\"NaN\")").is_nan());
    assert!(numero("str2double(\"-nan\")").is_nan());
    for s in [
        "", " ", "abc", "1,5", "1.2.3", "--1", "1e", "e5", ".", "+", "1 2", "0x10", "1_000", "١٢", "infx",
        "nanx", "1e5e5", "2i", "+-1",
    ] {
        assert!(numero(&format!("str2double({})", lit(s))).is_nan(), "{s:?}");
    }
}

/// Erros das funções de texto, com identificadores estáveis.
#[test]
fn erros_das_funcoes_de_texto() {
    let arg = "chimalab:execucao:argumentos";
    let dim = "chimalab:runtime:dimensoesIncompativeis";
    let casos: &[(&str, &str, &str)] = &[
        ("upper(3)", arg, "veio double"),
        ("lower(true)", arg, "veio logical"),
        ("strip(x -> x)", arg, "veio uma função"),
        ("str2double(3)", arg, "precisa ser um texto"),
        ("replace(\"a\", 1, \"b\")", arg, "o trecho procurado"),
        ("replace(\"a\", \"a\", 1)", arg, "o trecho novo"),
        ("replace(1, \"a\", \"b\")", arg, "o texto"),
        ("replace(\"x\", \"\", \"y\")", arg, "não pode ser vazio"),
        ("contains(\"a\", 1)", arg, "o trecho"),
        ("startswith(1, \"a\")", arg, "o texto"),
        ("upper()", arg, "aceita 1 argumento"),
        ("upper(\"a\", \"b\")", arg, "aceita 1 argumento"),
        ("replace(\"a\", \"b\")", arg, "aceita 3 argumento"),
        ("contains(\"a\")", arg, "aceita 2 argumento"),
        ("upper([\"ab\"; \"cd\"])", dim, "2×2"),
        ("endswith(\"a\", [\"ab\"; \"cd\"])", dim, "2×2"),
        ("str2double(char(zeros(2, 1) + 49))", dim, "2×1"),
    ];
    for &(src, id, trecho) in casos {
        let (i, m) = erro(src);
        assert_eq!(i, id, "{src}: {m}");
        assert!(m.contains(trecho), "{src}: {m}");
    }
    // Vazio de outra forma ainda conta como texto vazio.
    assert_eq!(texto("upper(char(zeros(0, 3)))"), "");
}

/// As funções novas estão na lista de embutidas e na ajuda.
#[test]
fn funcoes_de_texto_registradas() {
    let todas = chimalab_runtime::embutidas();
    for f in [
        "upper",
        "lower",
        "strip",
        "replace",
        "startswith",
        "endswith",
        "contains",
        "str2double",
        "split",
        "join",
        "format",
        "str",
    ] {
        assert!(todas.contains(&f), "{f}");
        let ajuda = console(&format!("help({f})"));
        assert!(ajuda.contains(f), "{f}: {ajuda}");
    }
}

/// `format(x, spec)` e `str(x)`: o formatador das f-strings como função, com os sinalizadores
/// `+` e `0`.
#[test]
fn format_e_str() {
    assert_eq!(texto("format(pi, \".3f\")"), "3.142");
    assert_eq!(texto("format(pi)"), "3.141592654");
    assert_eq!(texto("str(42)"), "42");
    assert_eq!(texto("str(-0.5)"), "-0.5");
    assert_eq!(texto("str(\"ab\")"), "ab");
    assert_eq!(texto("str(true)"), "true");
    assert_eq!(texto("str(1 + 2i)"), "1 + 2i");
    assert_eq!(texto("str([1 2; 3 4])"), "[1 2; 3 4]");
    assert_eq!(texto("str([])"), "[]");
    assert_eq!(texto("str(int8(-7))"), "-7");
    assert_eq!(texto("str({a = 1})"), "registro (a)");
    assert_eq!(texto("str(sqrt)"), "função embutida sqrt");
    assert_eq!(texto("format(\"ab\", \">5\")"), "   ab");
    assert_eq!(texto("format(\"ab\", \"^6\")"), "  ab  ");
    assert_eq!(texto("\"v\" + str(3)"), "v3");
    // Sinalizadores.
    assert_eq!(texto("format(7, \"03d\")"), "007");
    assert_eq!(texto("format(12345, \"03d\")"), "12345", "a largura é mínima");
    assert_eq!(texto("format(-3.14159, \"08.2f\")"), "-0003.14");
    assert_eq!(texto("format(2.5, \"+.1f\")"), "+2.5");
    assert_eq!(texto("format(0, \"+d\")"), "+0");
    assert_eq!(texto("format(-0.0, \"+.1f\")"), "-0.0");
    assert_eq!(texto("format([1 -2], \"+03d\")"), "[+01 -02]");
    assert_eq!(texto("format(int8(-5), \"04d\")"), "-005");
    assert_eq!(texto("format(uint8(5), \"+d\")"), "+5");
    assert_eq!(texto("format(1e5, \"+010.2e\")"), "+01.00e+05");
    assert_eq!(texto("format([Inf NaN 1], \"+05.1f\")"), "[ +Inf   NaN +01.0]");
    assert_eq!(texto("f\"{7:03d}\""), "007");
    // Sobre listas: um texto por elemento.
    match roda("r = format({1, 2.5}, \"05.1f\")").variavel("r") {
        Some(Obj::Lista(l)) => {
            let t: Vec<String> = l
                .as_slice()
                .iter()
                .map(|o| match o {
                    Obj::Array(Value::Char(a)) => a.as_slice().iter().collect(),
                    o => panic!("{o:?}"),
                })
                .collect();
            assert_eq!(t, ["001.0", "002.5"]);
        }
        o => panic!("{o:?}"),
    }
    let fmt = "chimalab:execucao:formatoInvalido";
    for src in [
        "format(pi, \"x\")",
        "format(1, \"0\")",
        "format(1, \"<05\")",
        "format(true, \"+\")",
        "format(\"a\", \"05\")",
        "format(1 + 1i, \"+\")",
        "format(1.5, \"d\")",
    ] {
        assert_eq!(erro(src).0, fmt, "{src}");
    }
    assert_eq!(erro("format(1, 2)").0, "chimalab:execucao:argumentos");
    assert_eq!(erro("format()").0, "chimalab:execucao:argumentos");
    assert_eq!(erro("str(1, 2)").0, "chimalab:execucao:argumentos");
}

/// Texto qualquer de até 12 caracteres, com acentos, espaços e símbolos.
fn txt() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            proptest::char::range('a', 'e'),
            proptest::char::range('A', 'E'),
            Just(' '),
            Just('\t'),
            Just('ç'),
            Just('Ã'),
            Just('ß'),
            Just('"'),
            Just('\\'),
            Just('Σ'),
            Just('€'),
        ],
        0..12,
    )
    .prop_map(|v| v.into_iter().collect())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// `+` é a concatenação: oráculo `String` do Rust, e associatividade.
    #[test]
    fn prop_mais_concatena(a in txt(), b in txt(), c in txt()) {
        let (la, lb, lc) = (lit(&a), lit(&b), lit(&c));
        prop_assert_eq!(texto(&format!("{la} + {lb}")), format!("{a}{b}"));
        prop_assert_eq!(
            texto(&format!("({la} + {lb}) + {lc}")),
            texto(&format!("{la} + ({lb} + {lc})"))
        );
        prop_assert_eq!(texto(&format!("{la} + {lb}")), texto(&format!("[{la} {lb}]")));
    }

    /// Caixa e espaços: oráculos da biblioteca padrão; idempotência.
    #[test]
    fn prop_caixa_e_strip(s in txt()) {
        let l = lit(&s);
        prop_assert_eq!(texto(&format!("upper({l})")), s.to_uppercase());
        prop_assert_eq!(texto(&format!("lower({l})")), s.to_lowercase());
        prop_assert_eq!(texto(&format!("strip({l})")), s.trim());
        prop_assert_eq!(texto(&format!("strip(strip({l}))")), s.trim());
        prop_assert_eq!(texto(&format!("upper(upper({l}))")), s.to_uppercase());
    }

    /// `replace` igual a `str::replace`; prefixo, sufixo e busca iguais aos do Rust; a troca de
    /// um trecho por ele mesmo não muda nada; depois de trocar, `de` só aparece se `para` o criar.
    #[test]
    fn prop_replace_e_buscas(s in txt(), de in txt(), para in txt()) {
        let (ls, ld, lp) = (lit(&s), lit(&de), lit(&para));
        if de.is_empty() {
            let (id, _) = erro(&format!("replace({ls}, {ld}, {lp})"));
            prop_assert_eq!(id, "chimalab:execucao:argumentos");
        } else {
            prop_assert_eq!(texto(&format!("replace({ls}, {ld}, {lp})")), s.replace(&de, &para));
            prop_assert_eq!(texto(&format!("replace({ls}, {ld}, {ld})")), s.clone());
        }
        prop_assert_eq!(logico(&format!("startswith({ls}, {ld})")), s.starts_with(&de));
        prop_assert_eq!(logico(&format!("endswith({ls}, {ld})")), s.ends_with(&de));
        prop_assert_eq!(logico(&format!("contains({ls}, {ld})")), s.contains(&de));
        // Um texto sempre começa, termina e contém a si mesmo, e com o outro grudado.
        let q = format!("startswith({ls} + {ld}, {ls})");
        prop_assert!(logico(&q));
        let q = format!("endswith({ld} + {ls}, {ls})");
        prop_assert!(logico(&q));
        let q = format!("contains({ld} + {ls} + {lp}, {ls})");
        prop_assert!(logico(&q));
    }

    /// `format` contra o `format!` do Rust: casas fixas, inteiros com zeros e sinal; e
    /// `str2double(format(x, ".17g"))` devolve `x` exatamente.
    #[test]
    fn prop_format_contra_rust(
        x in proptest::num::f64::NORMAL | proptest::num::f64::ZERO,
        k in -100_000i64..100_000,
        p in 0usize..12,
        w in 1usize..12,
    ) {
        prop_assume!(x.abs() < 1e15);
        prop_assert_eq!(texto(&format!("format({x:e}, \".{p}f\")")), format!("{x:.p$}"));
        prop_assert_eq!(texto(&format!("format({k}, \"0{w}d\")")), format!("{k:0w$}"));
        prop_assert_eq!(texto(&format!("format({k}, \"+0{w}d\")")), format!("{k:+0w$}"));
        prop_assert_eq!(texto(&format!("format({k}, \"{w}d\")")), format!("{k:>w$}"));
        let r = numero(&format!("str2double(format({x:e}, \".17g\"))"));
        prop_assert_eq!(r.to_bits(), x.to_bits());
    }

    /// `str2double` lê de volta o que o Rust escreve de qualquer `f64` finito (ida e volta
    /// exata, nas formas decimal e científica).
    #[test]
    fn prop_str2double_ida_e_volta(x in proptest::num::f64::NORMAL | proptest::num::f64::SUBNORMAL | proptest::num::f64::ZERO) {
        for s in [format!("{x}"), format!("{x:e}"), format!("{x:E}"), format!(" {x:e}\t")] {
            let r = numero(&format!("str2double(\"{s}\")"));
            prop_assert_eq!(r.to_bits(), x.to_bits(), "{}", s);
        }
    }
}
