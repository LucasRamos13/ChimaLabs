//! Listas e registros (DT-41, F009): literais, índice único (elemento × sublista), atribuição
//! com crescimento e remoção, campos, listas de registros, espalhamento `...`,
//! desempacotamento, `for`, exibição, embutidas e `split`/`join` (F010). Oráculos: `Vec` e
//! `str::split` do Rust e identidades (ida e volta).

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

fn id(src: &str) -> String {
    erro(src).0
}

/// Números de uma variável (array).
fn num(src: &str, nome: &str) -> Vec<f64> {
    match roda(src).variavel(nome) {
        Some(Obj::Array(v)) => v.to_f64s().unwrap(),
        outro => panic!("{src:?} {nome}: {outro:?}"),
    }
}

fn obj(src: &str, nome: &str) -> Obj {
    roda(src)
        .variavel(nome)
        .cloned()
        .unwrap_or_else(|| panic!("{src:?}: sem {nome}"))
}

fn verdade(src: &str) -> bool {
    match roda(&format!("r = {src}")).variavel("r") {
        Some(Obj::Array(Value::Logical(a))) if a.numel() == 1 => a.as_slice()[0],
        outro => panic!("{src:?}: {outro:?}"),
    }
}

/// Literal de texto da linguagem para `s`.
fn lit(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Textos de uma lista.
fn textos(o: &Obj) -> Vec<String> {
    let Obj::Lista(l) = o else {
        panic!("não é lista: {o:?}")
    };
    l.as_slice()
        .iter()
        .map(|x| match x {
            Obj::Array(Value::Char(t)) => t.as_slice().iter().collect(),
            outro => panic!("não é texto: {outro:?}"),
        })
        .collect()
}

/// CA do F009: `[s.a]` concatena os campos de uma lista de registros (aqui `[ps.a...]`).
#[test]
fn f009_ca1_campos_de_lista_de_registros_concatenam() {
    let src = "ps = {{a = 1, b = \"x\"}, {a = [2 3], b = \"y\"}, {a = 4, b = \"z\"}}\nv = [ps.a...]";
    assert_eq!(num(src, "v"), [1.0, 2.0, 3.0, 4.0]);
    // `ps.b` é a lista dos campos; `join` monta um texto.
    assert_eq!(textos(&obj(&format!("{src}\nb = ps.b"), "b")), ["x", "y", "z"]);
    // Os campos de cada elemento também se leem um a um.
    assert_eq!(
        num("ps = {{a = 1}, {a = 2}}\nv = [ps[1].a; ps[2].a]", "v"),
        [1.0, 2.0]
    );
    // Um elemento sem o campo é erro.
    assert_eq!(
        id("ps = {{a = 1}, {b = 2}}\nps.a"),
        "chimalab:execucao:campoAusente"
    );
    assert_eq!(id("ps = {{a = 1}, 3}\nps.a"), "chimalab:execucao:campoAusente");
}

/// CA do F009: `fields` preserva a ordem de criação (literal, atribuição e `record`).
#[test]
fn f009_ca2_fields_preserva_a_ordem() {
    assert_eq!(
        textos(&obj("r = {z = 1, a = 2, m = 3}\nf = fields(r)", "f")),
        ["z", "a", "m"]
    );
    assert_eq!(
        textos(&obj("r.b = 1\nr.a = 2\nr.b = 3\nf = fields(r)", "f")),
        ["b", "a"],
        "redefinir não muda a ordem"
    );
    assert_eq!(
        textos(&obj("r = record(y=1, x=2)\nf = fields(r)", "f")),
        ["y", "x"]
    );
    assert_eq!(
        textos(&obj(
            "r = {a = 1, b = 2, c = 3}\nr = rmfield(r, \"b\")\nr.b = 0\nf = fields(r)",
            "f"
        )),
        ["a", "c", "b"]
    );
    assert_eq!(textos(&obj("f = fields(record())", "f")).len(), 0);
    // `{}` é a lista vazia, não um registro.
    assert_eq!(id("fields({})"), "chimalab:execucao:argumentos");
}

/// CA do F009: `c{2:3}` em várias saídas é aqui `a, b = c[2:3]` (desempacota) e `f(c[2:3]...)`.
#[test]
fn f009_ca3_sublista_em_varias_saidas() {
    let src = "c = {10, \"dois\", [3 4], 5}\na, b = c[2:3]";
    let it = roda(src);
    assert_eq!(it.variavel("a"), Some(&Obj::Array(Value::text("dois"))));
    assert_eq!(
        it.variavel("b"),
        Some(&Obj::Array(Value::doubles(&[1, 2], vec![3.0, 4.0])))
    );
    assert_eq!(
        num("c = {1, 2, 3}\nf = (x, y) -> 10 * x + y\nr = f(c[2:3]...)", "r"),
        [23.0]
    );
    assert_eq!(num("c = {4, 9}\nr = max(c...)", "r"), [9.0]);
    assert_eq!(
        id("c = {1, 2, 3}\na, b = c"),
        "chimalab:execucao:desempacotamento"
    );
    assert_eq!(id("a, b = 3"), "chimalab:execucao:variasSaidas");
}

/// Literais: formas, linhas, vazios, aninhamento, vírgula no fim e quebras de linha.
#[test]
fn literais_de_lista() {
    let forma = |src: &str| match obj(&format!("c = {src}"), "c") {
        Obj::Lista(l) => l.dims().to_vec(),
        o => panic!("{o:?}"),
    };
    assert_eq!(forma("{}"), [0, 0]);
    assert_eq!(forma("{1}"), [1, 1]);
    assert_eq!(forma("{1, 2, 3}"), [1, 3]);
    assert_eq!(forma("{1, 2, 3,}"), [1, 3]);
    assert_eq!(forma("{1; 2; 3}"), [3, 1]);
    assert_eq!(forma("{1, 2; 3, 4; 5, 6}"), [3, 2]);
    assert_eq!(forma("{\n  1,\n  \"a\",\n}"), [1, 2]);
    assert_eq!(forma("{{}, {}}"), [1, 2]);
    assert_eq!(forma("{1, 2;}"), [1, 2]);
    // Ordem de coluna: c[2] de {1, 2; 3, 4} é 3.
    assert_eq!(num("c = {1, 2; 3, 4}\nx = c[2]", "x"), [3.0]);
    assert_eq!(num("c = {1, 2; 3, 4}\nx = c[1, 2]", "x"), [2.0]);
    // Elementos de qualquer tipo, inclusive funções e listas.
    assert_eq!(
        num("c = {x -> 2 * x, sqrt}\nf = c[1]\ng = c[2]\nr = f(g(16))", "r"),
        [8.0]
    );
    assert_eq!(num("c = {1, {2, {3}}}\nr = c[2][2][1]", "r"), [3.0]);
    assert_eq!(id("c = {1, 2; 3}"), "chimalab:runtime:dimensoesIncompativeis");
    assert_eq!(id("c = {1 2}"), "chimalab:sintaxe:tokenInesperado");
    assert_eq!(id("c = {1,, 2}"), "chimalab:sintaxe:tokenInesperado");
}

/// Índice único: escalares dão o elemento; intervalos, vetores e lógicos dão sublista.
#[test]
fn elemento_e_sublista() {
    let base = "c = {10, \"b\", [1 2], {4}}\n";
    let tipo = |e: &str| match obj(&format!("{base}x = {e}"), "x") {
        Obj::Lista(l) => format!("lista {:?}", l.dims()),
        Obj::Array(v) => format!("array {:?}", v.dims()),
        o => format!("{o:?}"),
    };
    assert_eq!(tipo("c[1]"), "array [1, 1]");
    assert_eq!(tipo("c[end]"), "lista [1, 1]", "o elemento é a lista {{4}}");
    assert_eq!(tipo("c[3]"), "array [1, 2]");
    assert_eq!(tipo("c[2:3]"), "lista [1, 2]");
    assert_eq!(tipo("c[2:2]"), "lista [1, 1]", "intervalo escrito: sublista");
    assert_eq!(tipo("c[[2]]"), "lista [1, 1]", "matriz escrita: sublista");
    assert_eq!(tipo("c[[1 3]]"), "lista [1, 2]");
    assert_eq!(tipo("c[[true false true false]]"), "lista [1, 2]");
    assert_eq!(tipo("c[:]"), "lista [4, 1]");
    assert_eq!(tipo("c[1:0]"), "lista [1, 0]");
    let k = "k = 2\n";
    assert_eq!(
        obj(&format!("{base}{k}x = c[k]"), "x"),
        Obj::Array(Value::text("b"))
    );
    // Sem copiar: o mesmo resultado lendo de uma expressão.
    assert_eq!(
        obj(&format!("{base}x = {{10, \"b\"}}[2]"), "x"),
        Obj::Array(Value::text("b"))
    );
    assert_eq!(
        id(&format!("{base}c[5]")),
        "chimalab:runtime:indiceForaDosLimites"
    );
    assert_eq!(id(&format!("{base}c[0]")), "chimalab:runtime:indiceInvalido");
    assert_eq!(id(&format!("{base}c[1.5]")), "chimalab:runtime:indiceInvalido");
    assert_eq!(id(&format!("{base}c(1)")), "chimalab:execucao:chamarArray");
    let (_, m) = erro(&format!("{base}c(1)"));
    assert!(m.contains("é uma lista") && m.contains("c[…]"), "{m}");
}

/// Atribuição: troca, acréscimo, lacuna preenchida com `[]`, vários, remoção, aninhada.
#[test]
fn atribuicao_em_listas() {
    let c = |src: &str| obj(src, "c");
    let l = |v: Vec<Obj>| Obj::lista(v);
    let n = |x: f64| Obj::Array(Value::scalar(x));
    let vazio = Obj::Array(Value::doubles(&[0, 0], vec![]));
    assert_eq!(
        c("c = {1, 2}\nc[2] = \"x\""),
        l(vec![n(1.0), Obj::Array(Value::text("x"))])
    );
    assert_eq!(
        c("c = {}\nc[end + 1] = 5\nc[end + 1] = 6"),
        l(vec![n(5.0), n(6.0)])
    );
    assert_eq!(c("c = {1}\nc[3] = 3"), l(vec![n(1.0), vazio.clone(), n(3.0)]));
    assert_eq!(
        c("c = {1, 2, 3}\nc[[1 3]] = {7, 9}"),
        l(vec![n(7.0), n(2.0), n(9.0)])
    );
    assert_eq!(c("c = {1, 2, 3}\nc[2:3] = {}"), l(vec![n(1.0)]));
    assert_eq!(c("c = {1, 2, 3}\nc[[true false true]] = {}"), l(vec![n(2.0)]));
    // Elemento que é uma lista vazia (índice escalar troca, não apaga).
    assert_eq!(
        c("c = {1, 2}\nc[2] = {}"),
        l(vec![
            n(1.0),
            Obj::Lista(chimalab_array::NdArray::from_shape_vec(&[0, 0], vec![]).unwrap())
        ])
    );
    // Variável nova ou `[]` com valor que não é array: vira lista.
    assert_eq!(c("c[2] = {1}"), l(vec![vazio.clone(), l(vec![n(1.0)])]));
    assert_eq!(c("c = []\nc[1] = sqrt"), l(vec![Obj::Embutida("sqrt")]));
    // Variável nova com array: continua numérico.
    assert_eq!(num("c[3] = 1", "c"), [0.0, 0.0, 1.0]);
    // Aninhada: elemento de lista dentro de lista, e array dentro de lista.
    assert_eq!(
        c("c = {1, {2, 3}}\nc[2][1] = 20"),
        l(vec![n(1.0), l(vec![n(20.0), n(3.0)])])
    );
    assert_eq!(
        c("c = {[1 2 3]}\nc[1][end] = 30"),
        l(vec![Obj::Array(Value::doubles(&[1, 3], vec![1.0, 2.0, 30.0]))])
    );
    // `+=` num elemento.
    assert_eq!(c("c = {1, 2}\nc[2] += 5"), l(vec![n(1.0), n(7.0)]));
    // Erros deixam a variável intacta.
    let mut it = Interpretador::new();
    it.executa("c = {1, {2}}");
    let antes = it.variavel("c").cloned();
    for src in [
        "c[2:3] = 5",
        "c[0] = 1",
        "c[[1 2]] = {1, 2, 3}",
        "c[2][1].x[0] = 1",
        "c[1:2][1] = 0",
    ] {
        assert!(it.executa(src).erro.is_some(), "{src}");
        assert_eq!(it.variavel("c").cloned(), antes, "{src}");
    }
    assert_eq!(id("c = {1, 2}\nc[1:2] = 5"), "chimalab:execucao:argumentos");
    assert_eq!(id("x = [1 2]\nx[1] = {3}"), "chimalab:execucao:esperavaArray");
    assert_eq!(id("x = [1 2]\nx[1] = sqrt"), "chimalab:execucao:funcaoComoValor");
    assert_eq!(id("x = [1 2]\nx[1] = {a = 1}"), "chimalab:execucao:esperavaArray");
    assert_eq!(id("v = [1 2]\nv[1][1] = 0"), "chimalab:execucao:naoSuportado");
}

/// Registros: literal, leitura, criação, alteração, campo dinâmico, `.T`, aninhados, erros.
#[test]
fn registros() {
    let p = "p = {nome = \"Ana\", idade = 30}\n";
    assert_eq!(num(&format!("{p}x = p.idade"), "x"), [30.0]);
    assert_eq!(num(&format!("{p}p.idade += 1\nx = p.idade"), "x"), [31.0]);
    assert_eq!(num(&format!("{p}x = p[\"idade\"]"), "x"), [30.0]);
    assert_eq!(
        num(&format!("{p}k = \"idade\"\np[k] = 40\nx = p.idade"), "x"),
        [40.0]
    );
    assert_eq!(num("q.a.b.c = 7\nx = q.a.b.c", "x"), [7.0]);
    assert_eq!(num("q = []\nq.a = 1\nx = q.a", "x"), [1.0]);
    assert_eq!(num("r = {T = 5, H = 6}\nx = r.T + r.H", "x"), [11.0]);
    assert_eq!(
        num("r = {v = [1 2 3]}\nr.v[2] = 20\nx = r.v", "x"),
        [1.0, 20.0, 3.0]
    );
    assert_eq!(
        num("r = {}\nr = {a = {1, 2}}\nr.a[end + 1] = 3\nx = numel(r.a)", "x"),
        [3.0]
    );
    assert_eq!(
        num("ps = {{n = 1}, {n = 2}}\nps[2].n = 20\nx = [ps.n...]", "x"),
        [1.0, 20.0]
    );
    assert_eq!(num("ps = {}\nps[2].n = 5\nx = ps[2].n", "x"), [5.0]);
    // Registro vazio por `record()`.
    assert_eq!(console("r = record()"), "r = registro sem campos");
    // Erros.
    let (i, m) = erro(&format!("{p}p.idde"));
    assert_eq!(i, "chimalab:execucao:campoAusente");
    assert!(
        m.contains("você quis dizer `idade`") && m.contains("campos: nome, idade"),
        "{m}"
    );
    assert_eq!(id(&format!("{p}p[1]")), "chimalab:execucao:argumentos");
    assert_eq!(id(&format!("{p}p[\"a\", \"b\"]")), "chimalab:execucao:argumentos");
    assert_eq!(id(&format!("{p}p[\"x\"]")), "chimalab:execucao:campoAusente");
    assert_eq!(id("x = [1 2]\nx.a = 1"), "chimalab:execucao:campoAusente");
    assert_eq!(id("x = [1 2]\nx.a"), "chimalab:execucao:campoAusente");
    assert_eq!(id("f = sqrt\nf.a"), "chimalab:execucao:campoAusente");
    assert_eq!(id("c = {1}\nc.a = 1"), "chimalab:execucao:campoAusente");
    assert_eq!(id("{a = 1, 2}"), "chimalab:sintaxe:listaMisturada");
    assert_eq!(id("{1, a = 2}"), "chimalab:sintaxe:listaMisturada");
    assert_eq!(id("{a = 1, a = 2}"), "chimalab:sintaxe:campoRepetido");
    assert_eq!(id("{if = 1}"), "chimalab:sintaxe:palavraReservada");
    // `==` dentro de lista não é campo.
    assert!(matches!(obj("a = 1\nc = {a == 1}", "c"), Obj::Lista(_)));
    // Semântica de valor: a cópia não muda com o original.
    assert_eq!(num("a = {x = 1}\nb = a\na.x = 2\nr = b.x", "r"), [1.0]);
    assert_eq!(num("a = {1, 2}\nb = a\na[1] = 9\nr = b[1]", "r"), [1.0]);
}

/// Espalhamento: em chamadas, matrizes e listas; arrays também se espalham; fora de lugar é
/// erro de sintaxe.
#[test]
fn espalhamento() {
    assert_eq!(num("c = {1, 2}\nv = [c..., 3]", "v"), [1.0, 2.0, 3.0]);
    assert_eq!(num("c = {[1 2], [3]}\nv = [c...]", "v"), [1.0, 2.0, 3.0]);
    assert_eq!(
        num("v = [3 4]\nr = hypot(v...)", "r"),
        [5.0],
        "um array espalha os elementos"
    );
    assert_eq!(
        textos(&obj("a = {\"x\"}\nb = {\"y\", \"z\"}\nc = {a..., b...}", "c")),
        ["x", "y", "z"]
    );
    assert_eq!(
        textos(&obj("c = {\"ab\"...}", "c")),
        ["a", "b"],
        "um texto espalha os caracteres"
    );
    assert_eq!(num("c = {}\nv = [c...]", "v"), Vec::<f64>::new());
    assert_eq!(num("f = (a, b, c) -> a + b * c\nr = f({1, 2}..., 3)", "r"), [7.0]);
    assert_eq!(
        id("c = {1, {2}}\nv = [c...]"),
        "chimalab:runtime:classesIncompativeis"
    );
    assert_eq!(id("f = sqrt\nv = {f...}"), "chimalab:execucao:argumentos");
    for src in ["x = c...", "c... + 1", "A[c...]", "a = {x = c...}"] {
        let i = id(&format!("c = {{1}}\n{src}"));
        assert!(i.starts_with("chimalab:sintaxe:"), "{src}: {i}");
    }
}

/// `for` percorre os elementos (em ordem de coluna) e aceita `break`.
#[test]
fn for_em_listas() {
    assert_eq!(
        console("for x in {1, \"b\", [2 3]}:\n    disp(x)\n"),
        "1\nb\n1×2\n  2  3"
    );
    assert_eq!(console("for x in {1, 2; 3, 4}:\n    disp(x)\n"), "1\n3\n2\n4");
    assert_eq!(console("for x in {}:\n    disp(x)\n"), "");
    assert_eq!(
        num(
            "s = 0\nfor x in {1, 2, 3, 4}:\n    if x == 3:\n        break\n    s += x\n",
            "s"
        ),
        [3.0]
    );
    assert_eq!(
        id("for x in {a = 1}:\n    pass\n"),
        "chimalab:execucao:esperavaArray"
    );
}

/// Exibição de listas (resumo por elemento) e registros (um campo por linha).
#[test]
fn exibicao_de_conteineres() {
    assert_eq!(
        console("c = {1, \"a\", [1 2 3], {2}, {x = 1}, x -> x, sqrt, [], 1 + 2i, [1i 2]}"),
        "c = lista 1×10\n  [1] 1\n  [2] \"a\"\n  [3] 1×3 double\n  [4] lista 1×1\n  [5] registro (x)\n  [6] função anônima (x)\n  [7] função embutida sqrt\n  [8] [] (0×0)\n  [9] 1 + 2i\n  [10] 1×2 double complexo"
    );
    assert_eq!(console("c = {}"), "c = lista 0×0");
    assert_eq!(
        console("c = {1, 2; 3, 4}"),
        "c = lista 2×2\n  [1, 1] 1\n  [2, 1] 3\n  [1, 2] 2\n  [2, 2] 4"
    );
    assert_eq!(
        console("p = {nome = \"Ana\", notas = [7 8], f = {1}}"),
        "p = registro\n  nome: \"Ana\"\n  notas: 1×2 double\n  f: lista 1×1"
    );
    // Um nome sozinho mostra a variável (sem mexer em `ans`).
    assert_eq!(console("c = {1};\nc"), "c = lista 1×1\n  [1] 1");
    // Listas longas: os 3 primeiros e os 3 últimos.
    let t = console("c = {}\nfor k in 1:25:\n    c[k] = k;\n\nc");
    assert!(
        t.ends_with("c = lista 1×25\n  [1] 1\n  [2] 2\n  [3] 3\n  ⋮\n  [23] 23\n  [24] 24\n  [25] 25"),
        "{t}"
    );
    // disp e f-strings.
    assert_eq!(console("disp({a = 1})"), "registro\n  a: 1");
    assert_eq!(console("f\"{ {1, 2} }\""), "ans = \"lista 1×2\"");
}

/// Forma, classe, igualdade e `whos` com listas e registros.
#[test]
fn embutidas_com_conteineres() {
    assert_eq!(num("r = numel({1, 2; 3, 4})", "r"), [4.0]);
    assert_eq!(num("r = size({1; 2; 3})", "r"), [3.0, 1.0]);
    assert_eq!(num("r = size({1, 2}, 2)", "r"), [2.0]);
    assert_eq!(num("r = length({1, 2; 3, 4; 5, 6})", "r"), [3.0]);
    assert_eq!(num("r = ndims({})", "r"), [2.0]);
    assert_eq!(num("r = numel({a = 1, b = 2})", "r"), [1.0]);
    assert!(verdade("isempty({})"));
    assert!(!verdade("isempty({{}})"));
    assert_eq!(obj("r = class({})", "r"), Obj::Array(Value::text("list")));
    assert_eq!(obj("r = class({a = 1})", "r"), Obj::Array(Value::text("record")));
    assert!(verdade("isequal({1, \"a\", {2}}, {1, \"a\", {2}})"));
    assert!(
        verdade("isequal({1, 2}, {int8(1), 2})"),
        "como nos arrays, a classe não conta"
    );
    assert!(!verdade("isequal({1, 2}, {1; 2})"));
    assert!(!verdade("isequal({1}, {2})"));
    assert!(!verdade("isequal({NaN}, {NaN})"));
    assert!(!verdade("isequal({1}, 1)"));
    assert!(verdade("isequal({a = 1, b = {2}}, {b = {2}, a = 1})"));
    assert!(!verdade("isequal({a = 1}, {a = 1, b = 2})"));
    assert!(!verdade("isequal({a = 1}, {b = 1})"));
    assert!(verdade("isequal({sqrt}, {sqrt})"));
    assert!(verdade("isequal({1}, {1}, {1})"));
    assert!(verdade("islist({})") && !verdade("islist([])") && !verdade("islist({a = 1})"));
    assert!(verdade("isrecord({a = 1})") && !verdade("isrecord({})"));
    assert!(verdade("isfield({a = 1}, \"a\")"));
    assert!(!verdade("isfield({a = 1}, \"b\")"));
    assert!(!verdade("isfield(3, \"a\")"));
    assert_eq!(
        obj("r = isfield({a = 1, c = 2}, {\"a\", \"b\"; \"c\", \"d\"})", "r"),
        Obj::Array(Value::Logical(
            chimalab_array::NdArray::from_shape_vec(&[2, 2], vec![true, true, false, false]).unwrap()
        ))
    );
    assert_eq!(
        textos(&obj(
            "r = fields(rmfield({a = 1, b = 2, c = 3}, {\"a\", \"c\"}))\n",
            "r"
        )),
        ["b"]
    );
    let w = console("c = {1, [1 2]};\np = {a = int8(1)};\nf = sqrt;\nwhos()");
    assert_eq!(
        w,
        "nome  tamanho  classe    bytes\nc     1×2      list         24\nf     1×1      function      —\np     1×1      record        1"
    );
    // Erros das embutidas novas.
    let arg = "chimalab:execucao:argumentos";
    for (src, i) in [
        ("record(1)", arg),
        ("fields(3)", arg),
        ("fields({a = 1}, 2)", arg),
        ("rmfield({a = 1}, \"b\")", "chimalab:execucao:campoAusente"),
        ("rmfield({a = 1}, 3)", arg),
        ("rmfield({a = 1}, {3})", arg),
        ("rmfield(3, \"a\")", arg),
        ("isfield({a = 1}, 3)", arg),
        ("isfield({a = 1}, {3})", arg),
        ("islist()", arg),
        ("fields(r = 1)", arg),
        ("isequal({1})", arg),
    ] {
        assert_eq!(id(src), i, "{src}");
    }
    // Aritmética e condições pedem arrays.
    assert_eq!(id("c = {1}\nc + 1"), "chimalab:execucao:esperavaArray");
    assert_eq!(id("c = {1}\n1 + c"), "chimalab:execucao:esperavaArray");
    assert_eq!(id("if {1}:\n    pass\n"), "chimalab:execucao:esperavaArray");
    assert_eq!(id("f = sqrt\nf + 1"), "chimalab:execucao:funcaoComoValor");
}

/// `split` e `join` (F010, com as listas de textos).
#[test]
fn split_e_join() {
    let sp = |src: &str| textos(&obj(&format!("r = {src}"), "r"));
    assert_eq!(sp("split(\"  a b\\t\\nc  \")"), ["a", "b", "c"]);
    assert_eq!(sp("split(\"\")"), Vec::<String>::new());
    assert_eq!(sp("split(\"   \")"), Vec::<String>::new());
    assert_eq!(sp("split(\"a,,b\", \",\")"), ["a", "", "b"]);
    assert_eq!(sp("split(\",a,\", \",\")"), ["", "a", ""]);
    assert_eq!(sp("split(\"\", \",\")"), [""]);
    assert_eq!(sp("split(\"a::b::c\", \"::\")"), ["a", "b", "c"]);
    assert_eq!(sp("split(\"ação→ç\", \"→\")"), ["ação", "ç"]);
    assert_eq!(
        obj("r = join({\"a\", \"b\", \"c\"}, \", \")", "r"),
        Obj::Array(Value::text("a, b, c"))
    );
    assert_eq!(
        obj("r = join({\"a\", \"b\"})", "r"),
        Obj::Array(Value::text("ab"))
    );
    assert_eq!(obj("r = join({}, \"-\")", "r"), Obj::Array(Value::text("")));
    assert_eq!(obj("r = join({\"x\"}, \"-\")", "r"), Obj::Array(Value::text("x")));
    let arg = "chimalab:execucao:argumentos";
    assert_eq!(id("split(\"a\", \"\")"), arg);
    assert_eq!(id("split(3)"), arg);
    assert_eq!(id("split(\"a\", 1)"), arg);
    assert_eq!(id("split()"), arg);
    assert_eq!(id("split(\"a\", \",\", \",\")"), arg);
    assert_eq!(id("join(\"abc\")"), arg);
    let (_, m) = erro("join({\"a\", 2})");
    assert!(m.contains("elemento 2"), "{m}");
    assert_eq!(id("join({\"a\"}, 1)"), arg);
}

/// O exemplo da §4.9 da especificação, executado como está escrito.
#[test]
fn exemplo_da_especificacao_executa_como_escrito() {
    let doc = include_str!("../../../docs/linguagem/04-valores.md").replace("\r\n", "\n");
    let secao = doc.split("## 4.9").nth(1).expect("§4.9");
    let bloco = secao.split("```\n").nth(1).expect("bloco de código");
    let mut it = Interpretador::new();
    let linhas: Vec<&str> = bloco.lines().collect();
    let mut k = 0;
    let mut entradas = 0;
    while k < linhas.len() {
        let src = linhas[k].strip_prefix(">> ").expect("entrada");
        k += 1;
        let mut esperado = Vec::new();
        while k < linhas.len() && !linhas[k].starts_with(">> ") {
            esperado.push(linhas[k]);
            k += 1;
        }
        assert_eq!(it.executa(src).texto(), esperado.join("\n"), "entrada: {src}");
        entradas += 1;
    }
    assert_eq!(entradas, 5);
}

/// Texto qualquer curto (com o separador `,` às vezes, espaços e acentos).
fn txt() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            proptest::char::range('a', 'c'),
            Just(','),
            Just(' '),
            Just('\t'),
            Just('ç'),
            Just('"'),
        ],
        0..14,
    )
    .prop_map(|v| v.into_iter().collect())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// `split` igual ao do Rust (com separador: `str::split`; sem: `split_whitespace`), e
    /// `join(split(s, sep), sep) == s`.
    #[test]
    fn prop_split_join(s in txt(), sep in prop_oneof![Just(","), Just(", "), Just("ab")]) {
        let (ls, lsep) = (lit(&s), lit(sep));
        let r = textos(&obj(&format!("r = split({ls}, {lsep})"), "r"));
        prop_assert_eq!(r, s.split(sep).map(str::to_string).collect::<Vec<_>>());
        let r = textos(&obj(&format!("r = split({ls})"), "r"));
        prop_assert_eq!(r, s.split_whitespace().map(str::to_string).collect::<Vec<_>>());
        let j = obj(&format!("r = join(split({ls}, {lsep}), {lsep})"), "r");
        prop_assert_eq!(j, Obj::Array(Value::text(&s)));
    }

    /// Lista contra `Vec`: acrescentar, ler cada elemento, sublistas por intervalo, apagar um
    /// trecho, espalhar e recolher (`{c...}` é `c`), e desempacotar.
    #[test]
    fn prop_lista_contra_vec(xs in proptest::collection::vec(-50i32..50, 0..12), a in 0usize..12, b in 0usize..12) {
        let mut src = String::from("c = {}\n");
        for x in &xs {
            src.push_str(&format!("c[end + 1] = {x}\n"));
        }
        let it = roda(&src);
        let Some(Obj::Lista(l)) = it.variavel("c") else { panic!("lista") };
        let lidos: Vec<i32> = l.as_slice().iter().map(|o| match o {
            Obj::Array(v) => v.to_f64s().unwrap()[0] as i32,
            o => panic!("{o:?}"),
        }).collect();
        prop_assert_eq!(&lidos, &xs);
        for (k, x) in xs.iter().enumerate() {
            prop_assert_eq!(num(&format!("{src}y = c[{}]", k + 1), "y"), vec![f64::from(*x)]);
        }
        prop_assert_eq!(obj(&format!("{src}d = {{c...}}"), "d"), obj(&src, "c"));
        let v = num(&format!("{src}v = [c...]"), "v");
        prop_assert_eq!(v, xs.iter().map(|&x| f64::from(x)).collect::<Vec<_>>());
        let (i, j) = (a.min(b), a.max(b).min(xs.len()));
        if i < j {
            // Sublista c[i+1:j] e remoção do mesmo trecho.
            let sub = obj(&format!("{src}s = c[{}:{}]", i + 1, j), "s");
            let esperado: Vec<Obj> = xs[i..j].iter().map(|&x| Obj::Array(Value::scalar(f64::from(x)))).collect();
            prop_assert_eq!(sub, Obj::lista(esperado));
            let mut resto = xs.clone();
            resto.drain(i..j);
            let apagado = obj(&format!("{src}c[{}:{}] = {{}}", i + 1, j), "c");
            let Obj::Lista(ap) = apagado else { panic!("lista") };
            prop_assert_eq!(ap.numel(), resto.len());
        }
        if xs.len() == 2 {
            prop_assert_eq!(num(&format!("{src}p, q = c\nr = [q p]"), "r"), vec![f64::from(xs[1]), f64::from(xs[0])]);
        }
    }

    /// Registro: definir campos em qualquer ordem e lê-los de volta; `fields` na ordem da
    /// primeira criação.
    #[test]
    fn prop_registro_campos(ops in proptest::collection::vec((0usize..5, -9i32..9), 1..15)) {
        let nomes = ["a", "b", "c", "d", "e"];
        let mut src = String::from("r = record()\n");
        let mut ordem: Vec<&str> = Vec::new();
        let mut valores = std::collections::HashMap::new();
        for &(k, v) in &ops {
            src.push_str(&format!("r.{} = {v}\n", nomes[k]));
            if !ordem.contains(&nomes[k]) {
                ordem.push(nomes[k]);
            }
            valores.insert(nomes[k], v);
        }
        prop_assert_eq!(textos(&obj(&format!("{src}f = fields(r)"), "f")), ordem.clone());
        for n in &ordem {
            prop_assert_eq!(num(&format!("{src}x = r.{n}"), "x"), vec![f64::from(valores[n])]);
            prop_assert_eq!(num(&format!("{src}x = r[\"{n}\"]"), "x"), vec![f64::from(valores[n])]);
        }
    }
}

/// `[l1 l2]` e `[l1; l2]` juntam listas (com as regras de forma dos arrays; `{}` e `[]` somem).
#[test]
fn concatenacao_de_listas() {
    let l = |src: &str| match obj(&format!("r = {src}"), "r") {
        Obj::Lista(l) => (l.dims().to_vec(), l.into_vec()),
        o => panic!("{src:?}: {o:?}"),
    };
    let n = |x: f64| Obj::Array(Value::scalar(x));
    assert_eq!(l("[{1, 2} {3}]"), (vec![1, 3], vec![n(1.0), n(2.0), n(3.0)]));
    assert_eq!(
        l("[{1, 2}; {3, 4}]"),
        (vec![2, 2], vec![n(1.0), n(3.0), n(2.0), n(4.0)])
    );
    assert_eq!(l("[{1} {} [] {2}]"), (vec![1, 2], vec![n(1.0), n(2.0)]));
    assert_eq!(l("[{} {}]"), (vec![0, 0], vec![]));
    assert_eq!(l("[{1}; {}]"), (vec![1, 1], vec![n(1.0)]));
    assert_eq!(
        l("[{{1}}...]"),
        (vec![1, 1], vec![n(1.0)]),
        "espalhar uma lista de listas"
    );
    // Mesmo resultado que espalhar num literal de lista.
    assert_eq!(
        obj(
            "a = {1, \"x\"}\nb = {[2 3]}\nr = isequal([a b], {a..., b...})",
            "r"
        ),
        Obj::Array(Value::Logical(chimalab_array::NdArray::filled_nd(&[1, 1], true)))
    );
    let classes = "chimalab:runtime:classesIncompativeis";
    assert_eq!(id("[{1} 2]"), classes);
    assert_eq!(id("[1; {2}]"), classes);
    assert_eq!(id("[{1} \"a\"]"), classes);
    assert_eq!(id("[{1} {a = 1}]"), classes);
    let (_, m) = erro("[{1} 2]");
    assert!(m.contains("{c..., x}"), "{m}");
    assert_eq!(id("[{1, 2}; {3}]"), "chimalab:runtime:dimensoesIncompativeis");
    assert_eq!(id("[{1; 2} {3}]"), "chimalab:runtime:dimensoesIncompativeis");
}

/// Funções de texto sobre listas de textos (F010, CA de arrays de textos): textos voltam numa
/// lista da mesma forma; lógicos e números, num array da mesma forma.
#[test]
fn funcoes_de_texto_sobre_listas() {
    assert_eq!(
        textos(&obj("r = upper(strip({\"  ana \", \"Bia\"}))", "r")),
        ["ANA", "BIA"]
    );
    assert_eq!(textos(&obj("r = lower({\"ΟΔΟΣ\"})", "r")), ["οδος"]);
    assert_eq!(
        textos(&obj("r = replace({\"a-b\", \"c\", \"\"}, \"-\", \"+\")", "r")),
        ["a+b", "c", ""]
    );
    let m = obj(
        "c = {\"ana\", \"bia\"; \"alo\", \"x\"}\nr = startswith(c, \"a\")",
        "r",
    );
    assert_eq!(
        m,
        Obj::Array(Value::Logical(
            chimalab_array::NdArray::from_shape_vec(&[2, 2], vec![true, true, false, false]).unwrap()
        ))
    );
    assert_eq!(
        textos(&obj(
            "c = {\"ana\", \"bia\", \"alo\"}\nr = c[endswith(c, \"a\")]",
            "r"
        )),
        ["ana", "bia"]
    );
    assert!(matches!(
        obj("r = contains({\"xa\", \"b\"}, \"a\")", "r"),
        Obj::Array(Value::Logical(a)) if a.as_slice() == [true, false]
    ));
    match obj("r = str2double({\"1.5\"; \"x\"; \"-Inf\"})", "r") {
        Obj::Array(Value::Double(a)) => {
            assert_eq!(a.dims(), [3, 1]);
            let v = a.as_slice();
            assert!(v[0] == 1.5 && v[1].is_nan() && v[2] == f64::NEG_INFINITY);
        }
        o => panic!("{o:?}"),
    }
    match obj("r = upper({})", "r") {
        Obj::Lista(l) => assert_eq!(l.dims(), [0, 0]),
        o => panic!("{o:?}"),
    }
    match obj("r = startswith({}, \"a\")", "r") {
        Obj::Array(Value::Logical(a)) => assert_eq!(a.dims(), [0, 0]),
        o => panic!("{o:?}"),
    }
    let (i, m) = erro("upper({\"a\", 3})");
    assert_eq!(i, "chimalab:execucao:argumentos");
    assert!(m.starts_with("elemento 2: "), "{m}");
    let (i, m) = erro("contains({\"a\", {\"b\"}}, \"a\")");
    assert_eq!(i, "chimalab:execucao:argumentos");
    assert!(m.contains("elemento 2 é uma lista"), "{m}");
    assert_eq!(
        id("replace({\"a\"}, \"\", \"b\")"),
        "chimalab:execucao:argumentos"
    );
    // split e join não se aplicam elemento a elemento.
    assert_eq!(id("split({\"a b\"})"), "chimalab:execucao:argumentos");
}

/// Respostas à mutação do código de dezembro (`--in-diff`, 2026-12-20): cada caso falharia com
/// um mutante sobrevivente da rodada.
#[test]
fn mutacao_dezembro_listas_e_registros() {
    // `Obj::tipo` diz "um registro" (e não "uma função") nas mensagens.
    let (i, m) = erro("residue({a = 1}, 1)");
    assert_eq!(i, "chimalab:execucao:esperavaArray");
    assert!(m.contains("veio um registro"), "{m}");
    // Nome de campo: texto de uma linha só (matriz de caracteres de 2 linhas é recusada).
    assert_eq!(id("r = {a = 1}\nr[['ab'; 'cd']]"), "chimalab:execucao:argumentos");
    assert_eq!(
        id("r = {a = 1}\nr[['ab'; 'cd']] = 2"),
        "chimalab:execucao:argumentos"
    );
    assert_eq!(
        id("r = {a = 1}\nisfield(r, ['ab'; 'cd'])"),
        "chimalab:execucao:argumentos"
    );
    // Chamar com parênteses um array que não é nome (membro), em atribuição de várias saídas.
    let (i, m) = erro("r = {f = [1 2]}\na, b = r.f(1)");
    assert_eq!(i, "chimalab:execucao:chamarArray");
    assert!(m.contains("arrays se indexam com colchetes"), "{m}");
    // Sugestão de campo: até 2 edições em nomes com mais de 4 letras, 1 nos curtos.
    let m = erro("r = {abcde = 1}\nr.abxye").1;
    assert!(m.contains("você quis dizer `abcde`"), "{m}");
    let m = erro("r = {ab = 1}\nr.xy").1;
    assert!(!m.contains("quis dizer"), "{m}");
    // `navega` acha o elemento certo de uma lista 2-D (posição linear coluna a coluna) para
    // resolver `end` e saber se o elemento é registro.
    let base = "c = {1, [10 20 30]; {x = 1}, 4}\n";
    assert_eq!(
        num(&format!("{base}c[3][end] = 99\ny = c[1, 2]"), "y"),
        [10.0, 20.0, 99.0]
    );
    assert_eq!(
        num(&format!("{base}c[1, 2][end] = 99\ny = c[1, 2]"), "y"),
        [10.0, 20.0, 99.0]
    );
    assert_eq!(
        num(&format!("{base}c[2, 1][\"x\"] = 5\ny = c[2, 1].x"), "y"),
        [5.0]
    );
    assert_eq!(
        num(&format!("{base}c[2, 2][end + 1] = 5\ny = c[2, 2]"), "y"),
        [4.0, 5.0]
    );
    // Fora dos limites: o elemento ainda não existe, e `end` vale 0 (não o de outro elemento).
    assert_eq!(
        num(&format!("{base}c[3, 1][end + 1] = 7\ny = c[3, 1]"), "y"),
        [7.0]
    );
    // Array vazio num caminho: vira lista só se ainda há passos depois do índice ou se o valor
    // não é array.
    match obj("r = {x = []}\nr.x[2] = 5\ny = r.x", "y") {
        Obj::Array(v) => assert_eq!(v.to_f64s().unwrap(), [0.0, 5.0]),
        o => panic!("{o:?}"),
    }
    match obj("x = []\nx[2].a = 1", "x") {
        Obj::Lista(l) => assert_eq!(l.dims(), [1, 2]),
        o => panic!("{o:?}"),
    }
    assert_eq!(num("x = []\nx[2].a = 1\ny = x[2].a", "y"), [1.0]);
    // Exibição: até 20 elementos a lista aparece inteira; com 21, resumida.
    let lista = |n: usize| {
        let itens: Vec<String> = (1..=n).map(|k| k.to_string()).collect();
        format!("c = {{{}}}", itens.join(", "))
    };
    let t = console(&lista(20));
    assert!(
        !t.contains('⋮') && t.contains("[20] 20") && t.contains("[10] 10"),
        "{t}"
    );
    let t = console(&lista(21));
    assert!(t.contains('⋮') && !t.contains("[10] 10"), "{t}");
}
