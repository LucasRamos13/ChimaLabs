//! Dicionários (DT-41 item 5, F025): criação, leitura, inserção, remoção, chaves de texto,
//! número e lógico, tipo de chave fixo, ordem de inserção, semântica de valor, exibição e
//! erros. Oráculo das propriedades: `HashMap` mais um `Vec` com a ordem, do Rust.

use std::collections::HashMap;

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

fn obj(src: &str, nome: &str) -> Obj {
    roda(src)
        .variavel(nome)
        .cloned()
        .unwrap_or_else(|| panic!("{src:?}: sem {nome}"))
}

fn num(src: &str) -> Vec<f64> {
    match obj(&format!("r = {src}"), "r") {
        Obj::Array(v) => v.to_f64s().unwrap(),
        o => panic!("{src:?}: {o:?}"),
    }
}

fn texto(src: &str) -> String {
    match obj(&format!("r = {src}"), "r") {
        Obj::Array(Value::Char(t)) => t.as_slice().iter().collect(),
        o => panic!("{src:?}: {o:?}"),
    }
}

fn verdade(src: &str) -> bool {
    match obj(&format!("r = {src}"), "r") {
        Obj::Array(Value::Logical(a)) if a.numel() == 1 => a.as_slice()[0],
        o => panic!("{src:?}: {o:?}"),
    }
}

/// CA do F025: inserção e busca O(1) amortizado. Medição: 20 000 inserções e buscas pelo
/// interpretador; o tempo por operação não pode crescer com o tamanho (tabela de dispersão,
/// não busca linear). Proporção medida em 2026-12-19, build de depuração: ver F025.md.
#[test]
fn f025_ca1_insercao_e_busca_em_tempo_constante() {
    let tempo = |n: usize| {
        let src = format!(
            "d = dict()\nfor k in 1:{n}:\n    d[k] = k;\n\ns = 0\nfor k in 1:{n}:\n    s += d[k];\n\n"
        );
        let mut it = Interpretador::new();
        let t = std::time::Instant::now();
        let r = it.executa(&src);
        assert!(r.erro.is_none());
        let s = match it.variavel("s") {
            Some(Obj::Array(v)) => v.to_f64s().unwrap()[0],
            o => panic!("{o:?}"),
        };
        assert_eq!(s, (n * (n + 1) / 2) as f64);
        t.elapsed().as_secs_f64() / n as f64
    };
    tempo(500);
    let pequeno = tempo(2_000);
    let grande = tempo(20_000);
    // Linear daria 10×; aceita até 4× por ruído de máquina.
    assert!(
        grande < 4.0 * pequeno,
        "por operação: {pequeno:e} s × {grande:e} s"
    );
}

/// CA do F025: semântica de valor do dicionário (`b = a` copia; alterar um não muda o outro,
/// nem através de funções). O mapa de referência fica fora do DT-41.
#[test]
fn f025_ca2_semantica_de_valor() {
    assert_eq!(num("1\nd = dict(a=1)\ne = d\ne[\"a\"] = 2\nr = d[\"a\"]"), [1.0]);
    assert_eq!(
        num(
            "1\ndef muda(x):\n    x[\"a\"] = 99\n    return x\n\nd = dict(a=1)\ne = muda(d)\nr = [d[\"a\"] e[\"a\"]]"
        ),
        [1.0, 99.0]
    );
    assert_eq!(
        num("1\nd = dict(a=1)\nf = () -> d[\"a\"]\nd[\"a\"] = 5\nr = f()"),
        [1.0],
        "a anônima capturou o valor"
    );
    assert_eq!(
        num("1\nc = {dict(a=1)}\nd = c[1]\nd[\"a\"] = 7\nr = c[1][\"a\"]"),
        [1.0]
    );
}

/// Criação: vazio, nomeados, duas listas, arrays, chaves repetidas (vale a última, na posição
/// da primeira).
#[test]
fn criacao() {
    assert_eq!(console("d = dict()"), "d = dicionário vazio");
    assert_eq!(
        console("d = dict(a=1, b=\"x\")"),
        "d = dicionário com 2 entradas\n  \"a\" => 1\n  \"b\" => \"x\""
    );
    assert_eq!(
        console("d = dict({\"x\", \"y\", \"x\"}, {1, 2, 3})"),
        "d = dicionário com 2 entradas\n  \"x\" => 3\n  \"y\" => 2"
    );
    assert_eq!(
        console("d = dict([3 1 2], [30 10 20])"),
        "d = dicionário com 3 entradas\n  3 => 30\n  1 => 10\n  2 => 20"
    );
    assert_eq!(
        console("d = dict([true false], {\"s\", \"n\"})"),
        "d = dicionário com 2 entradas\n  true => \"s\"\n  false => \"n\""
    );
    assert_eq!(console("d = dict({}, {})"), "d = dicionário vazio");
    assert_eq!(console("d = dict([], [])"), "d = dicionário vazio");
    // Valores de qualquer tipo.
    assert_eq!(
        console("d = dict(f=sqrt, l={1}, r={a = 1}, m=[1 2; 3 4], e=dict())"),
        "d = dicionário com 5 entradas\n  \"f\" => função embutida sqrt\n  \"l\" => lista 1×1\n  \"r\" => registro (a)\n  \"m\" => 2×2 double\n  \"e\" => dicionário vazio"
    );
    let arg = "chimalab:execucao:argumentos";
    assert_eq!(id("dict({1, 2}, {1})"), arg);
    assert_eq!(id("dict(\"ab\", {1, 2})"), arg);
    assert_eq!(id("dict({1}, {1}, a=1)"), arg);
    assert_eq!(id("dict({1})"), arg);
    assert_eq!(id("dict(sqrt, {1})"), arg);
    assert_eq!(id("dict({1, \"a\"}, {1, 2})"), "chimalab:execucao:tipoDeChave");
    assert_eq!(id("dict({NaN}, {1})"), "chimalab:execucao:chaveInvalida");
}

/// Chaves: texto, números por valor (classe, `-0`, inteiros grandes exatos), lógicos.
#[test]
fn chaves() {
    let d = "d = dict({1, 2.5, -0, 1e300, -Inf}, {\"um\", \"dois e meio\", \"zero\", \"grande\", \"menos infinito\"})\n";
    assert_eq!(texto(&format!("1\n{d}r = d[0]")), "zero");
    assert_eq!(texto(&format!("1\n{d}r = d[-0]")), "zero");
    assert_eq!(texto(&format!("1\n{d}r = d[int8(1)]")), "um");
    assert_eq!(texto(&format!("1\n{d}r = d[single(2.5)]")), "dois e meio");
    assert_eq!(texto(&format!("1\n{d}r = d[1e300]")), "grande");
    assert_eq!(texto(&format!("1\n{d}r = d[-Inf]")), "menos infinito");
    assert_eq!(id(&format!("{d}d[true]")), "chimalab:execucao:tipoDeChave");
}

/// Inteiros grandes: `int64` distintos acima de 2^53 (iguais depois de passar a `f64`) são
/// chaves distintas; o `double` 2^62 encontra o `int64` 2^62.
#[test]
fn chaves_inteiras_grandes_sao_exatas() {
    let src = "a = int64(2)^62\nd = dict()\nd[a + int64(1)] = 1\nd[a] = 2\nd[uint64(2)^63] = 3\nn = numel(d)\na = d[a + int64(1)]\nb = d[2^62]";
    let it = roda(src);
    let v = |n: &str| match it.variavel(n) {
        Some(Obj::Array(v)) => v.to_f64s().unwrap()[0],
        o => panic!("{o:?}"),
    };
    assert_eq!((v("n"), v("a"), v("b")), (3.0, 1.0, 2.0));
}

/// Leitura, inserção, troca, `+=`, caminhos aninhados e a variável intacta após erros.
#[test]
fn leitura_e_atribuicao() {
    assert_eq!(num("1\nd = dict(a=1)\nd[\"a\"] += 10\nr = d[\"a\"]"), [11.0]);
    assert_eq!(
        num("1\nd = dict(a=[1 2 3])\nd[\"a\"][2] = 20\nr = d[\"a\"]"),
        [1.0, 20.0, 3.0]
    );
    assert_eq!(
        num("1\nd = dict(a=[1 2 3])\nd[\"a\"][end + 1] = 4\nr = d[\"a\"]"),
        [1.0, 2.0, 3.0, 4.0]
    );
    assert_eq!(num("1\nd = dict()\nd[\"r\"].x = 5\nr = d[\"r\"].x"), [5.0]);
    assert_eq!(
        num("1\nd = dict(a={x=1})\nd[\"a\"].y = 2\nr = [d[\"a\"].x d[\"a\"].y]"),
        [1.0, 2.0]
    );
    assert_eq!(
        num("1\nd = dict()\nd[\"l\"] = {}\nd[\"l\"][end + 1] = 3\nr = d[\"l\"][1]"),
        [3.0]
    );
    assert_eq!(
        num("1\nd = dict()\nd[\"x\"] = dict()\nd[\"x\"][\"y\"] = 9\nr = d[\"x\"][\"y\"]"),
        [9.0]
    );
    assert_eq!(num("1\nr = {dict(a=4)}[1][\"a\"]"), [4.0]);
    assert_eq!(num("1\nc = {dict(a=4)}\nc[1][\"b\"] = 5\nr = c[1][\"b\"]"), [5.0]);
    assert_eq!(num("1\nk = \"a\"\nd = dict(a=7)\nr = d[k]"), [7.0]);
    // A ordem de inserção não muda ao trocar o valor.
    assert_eq!(
        console("d = dict(a=1, b=2);\nd[\"a\"] = 3;\nd"),
        "d = dicionário com 2 entradas\n  \"a\" => 3\n  \"b\" => 2"
    );
    // A grafia da chave é a da primeira inserção.
    assert_eq!(
        console("d = dict();\nd[int8(3)] = 1;\nd[3] = 2;\nd"),
        "d = dicionário com 1 entrada\n  3 => 2"
    );
    let mut it = Interpretador::new();
    it.executa("d = dict(a=1, b={2})");
    let antes = it.variavel("d").cloned();
    for src in [
        "d[1] = 2",
        "d[NaN] = 2",
        "d[\"a\", \"b\"] = 2",
        "d[\"b\"][3].x[0] = 1",
        "d[\"a\"].x = 1",
        "d[\"zz\"] = undefined_",
    ] {
        assert!(it.executa(src).erro.is_some(), "{src}");
        assert_eq!(it.variavel("d").cloned(), antes, "{src}");
    }
}

/// `keys`, `values`, `get`, `haskey`, `rmkey`, `isdict`, forma, classe, igualdade, `whos`.
#[test]
fn embutidas_de_dicionario() {
    let d = "d = dict(b=2, a=1, c=3)\n";
    assert_eq!(
        console(&format!("{d}keys(d)")),
        "d = dicionário com 3 entradas\n  \"b\" => 2\n  \"a\" => 1\n  \"c\" => 3\nans = lista 1×3\n  [1] \"b\"\n  [2] \"a\"\n  [3] \"c\""
    );
    assert_eq!(num(&format!("1\n{d}r = [values(d)...]")), [2.0, 1.0, 3.0]);
    assert_eq!(num(&format!("1\n{d}r = get(d, \"a\", 0)")), [1.0]);
    assert_eq!(num(&format!("1\n{d}r = get(d, \"z\", 0)")), [0.0]);
    assert_eq!(num(&format!("1\n{d}r = numel(get(d, \"z\"))")), [0.0]);
    assert!(verdade(&format!("1\n{d}r = haskey(d, \"c\")")));
    assert!(!verdade(&format!("1\n{d}r = haskey(d, \"C\")")));
    assert_eq!(
        console(&format!("{d}e = rmkey(d, {{\"a\", \"c\"}});\ne")),
        "d = dicionário com 3 entradas\n  \"b\" => 2\n  \"a\" => 1\n  \"c\" => 3\ne = dicionário com 1 entrada\n  \"b\" => 2"
    );
    assert_eq!(
        num(&format!("1\n{d}e = rmkey(d, \"a\")\nr = [numel(d) numel(e)]")),
        [3.0, 2.0]
    );
    // Remover e reinserir põe a chave no fim.
    assert_eq!(
        console("d = rmkey(dict(a=1, b=2), \"a\");\nd[\"a\"] = 3;\nd"),
        "d = dicionário com 2 entradas\n  \"b\" => 2\n  \"a\" => 3"
    );
    assert!(verdade("isdict(dict())") && !verdade("isdict({})") && !verdade("isdict({a = 1})"));
    assert_eq!(num(&format!("1\n{d}r = numel(d)")), [3.0]);
    assert_eq!(num(&format!("1\n{d}r = length(d)")), [3.0]);
    assert_eq!(num(&format!("1\n{d}r = size(d)")), [3.0, 1.0]);
    assert!(verdade("isempty(dict())") && !verdade("isempty(dict(a=1))"));
    assert_eq!(texto("class(dict())"), "dict");
    assert!(verdade("isequal(dict(a=1, b={2}), dict(b={2}, a=1))"));
    assert!(!verdade("isequal(dict(a=1), dict(a=2))"));
    assert!(!verdade("isequal(dict(a=1), dict(b=1))"));
    assert!(!verdade("isequal(dict(a=1), dict(a=1, b=2))"));
    assert!(!verdade("isequal(dict(a=1), {a = 1})"));
    assert!(verdade("isequal(dict([1 2], [3 4]), dict([2 1], [4 3]))"));
    assert!(!verdade("isequal(dict({1}, {1}), dict({\"1\"}, {1}))"));
    assert_eq!(
        console("d = dict(a=int8(1), bb=[1 2]);\nwhos()"),
        "nome  tamanho  classe  bytes\nd     2×1      dict       29"
    );
    let arg = "chimalab:execucao:argumentos";
    for (src, i) in [
        ("keys({1})", arg),
        ("values(3)", arg),
        ("keys()", arg),
        ("get(dict(a=1))", arg),
        ("get(dict(a=1), \"a\", 1, 2)", arg),
        ("get({}, \"a\")", arg),
        ("get(dict(a=1), 1)", "chimalab:execucao:tipoDeChave"),
        ("get(dict(a=1), [1 2])", "chimalab:execucao:chaveInvalida"),
        ("haskey(dict(a=1), {1})", "chimalab:execucao:chaveInvalida"),
        ("haskey(dict(a=1), true)", "chimalab:execucao:tipoDeChave"),
        ("rmkey(dict(a=1), \"b\")", "chimalab:execucao:chaveAusente"),
        ("rmkey(dict(a=1), 1)", "chimalab:execucao:tipoDeChave"),
        ("rmkey({a = 1}, \"a\")", arg),
        ("keys(d = 1)", arg),
    ] {
        assert_eq!(id(src), i, "{src}");
    }
}

/// Erros de leitura e de uso, com as mensagens que orientam.
#[test]
fn erros() {
    let (i, m) = erro("d = dict(alfa=1)\nd[\"alfz\"]");
    assert_eq!(i, "chimalab:execucao:chaveAusente");
    assert!(
        m.contains("\"alfz\"") && m.contains("você quis dizer \"alfa\"") && m.contains("get("),
        "{m}"
    );
    let (_, m) = erro("d = dict(a=1)\nd[\"zzzz\"]");
    assert!(!m.contains("quis dizer"), "{m}");
    let (_, m) = erro("d = dict([1 2], [1 2])\nd[0.5]");
    assert!(m.contains("chave 0.5"), "{m}");
    let (_, m) = erro("d = dict([1 2], [1 2])\nd[7]");
    assert!(m.contains("chave 7"), "{m}");
    let (_, m) = erro("d = dict([true], [1])\nd[false]");
    assert!(m.contains("chave false"), "{m}");
    let (i, m) = erro("d = dict(a=1)\nd[1]");
    assert_eq!(i, "chimalab:execucao:tipoDeChave");
    assert!(m.contains("texto") && m.contains("número"), "{m}");
    assert_eq!(id("d = dict(a=1)\nd[1] = 2"), "chimalab:execucao:tipoDeChave");
    assert_eq!(id("d = dict()\nd[NaN] = 1"), "chimalab:execucao:chaveInvalida");
    assert_eq!(id("d = dict()\nd[1 + 2i] = 1"), "chimalab:execucao:chaveInvalida");
    assert_eq!(id("d = dict()\nd[[1 2]] = 1"), "chimalab:execucao:chaveInvalida");
    assert_eq!(id("d = dict()\nd[[]] = 1"), "chimalab:execucao:chaveInvalida");
    assert_eq!(id("d = dict()\nd[sqrt] = 1"), "chimalab:execucao:chaveInvalida");
    assert_eq!(id("d = dict()\nd[{1}] = 1"), "chimalab:execucao:chaveInvalida");
    assert_eq!(
        id("d = dict()\nd[[\"ab\"; \"cd\"]] = 1"),
        "chimalab:execucao:chaveInvalida"
    );
    assert_eq!(id("d = dict()\nd[1, 2]"), "chimalab:execucao:argumentos");
    assert_eq!(id("d = dict(a=1)\nd[end]"), "chimalab:sintaxe:endForaDeIndice");
    assert_eq!(id("d = dict(a=1)\nd.a"), "chimalab:execucao:campoAusente");
    assert_eq!(id("d = dict(a=1)\nd.a = 2"), "chimalab:execucao:campoAusente");
    let (i, m) = erro("d = dict(a=1)\nfor k in d:\n    pass\n");
    assert_eq!(i, "chimalab:execucao:esperavaArray");
    assert!(m.contains("keys(d)"), "{m}");
    assert_eq!(id("d = dict(a=1)\nd + 1"), "chimalab:execucao:esperavaArray");
    assert_eq!(id("d = dict(a=1)\nd(1)"), "chimalab:execucao:chamarArray");
    assert_eq!(id("d = dict(a=1)\nv = [d...]"), "chimalab:execucao:argumentos");
    // O tipo continua fixo depois de esvaziar.
    assert_eq!(
        id("d = rmkey(dict(a=1), \"a\")\nd[1] = 1"),
        "chimalab:execucao:tipoDeChave"
    );
}

/// Exibição: vazio, uma entrada, várias, longas (3 primeiras e 3 últimas), f-string, `disp`.
#[test]
fn exibicao() {
    assert_eq!(
        console("disp(dict(a=1))"),
        "dicionário com 1 entrada\n  \"a\" => 1"
    );
    assert_eq!(console("f\"{dict()}\""), "ans = \"dicionário vazio\"");
    assert_eq!(
        console("c = {dict(a=1)}"),
        "c = lista 1×1\n  [1] dicionário com 1 entrada"
    );
    let t = console("d = dict();\nfor k in 1:30:\n    d[k] = -k;\n\nd");
    assert_eq!(
        t,
        "d = dicionário com 30 entradas\n  1 => -1\n  2 => -2\n  3 => -3\n  ⋮\n  28 => -28\n  29 => -29\n  30 => -30"
    );
    assert_eq!(
        console("d = dict(a=1);\nd"),
        "d = dicionário com 1 entrada\n  \"a\" => 1"
    );
}

/// Operação sobre o dicionário do modelo (oráculo).
#[derive(Clone, Debug)]
enum Op {
    Poe(u8, i32),
    Tira(u8),
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        3 => (0u8..8, -99i32..99).prop_map(|(k, v)| Op::Poe(k, v)),
        1 => (0u8..8).prop_map(Op::Tira),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Sequências de inserções e remoções contra `HashMap` + ordem de inserção: conteúdo,
    /// ordem de `keys`, `numel`, `haskey` e `get`.
    #[test]
    fn prop_contra_hashmap(ops in proptest::collection::vec(op(), 0..30), texto in any::<bool>()) {
        let chave = |k: u8| if texto { format!("\"k{k}\"") } else { format!("{}", f64::from(k) - 3.5) };
        let mut src = String::from("d = dict()\n");
        let mut mapa: HashMap<u8, i32> = HashMap::new();
        let mut ordem: Vec<u8> = Vec::new();
        for o in &ops {
            match *o {
                Op::Poe(k, v) => {
                    src.push_str(&format!("d[{}] = {v}\n", chave(k)));
                    if mapa.insert(k, v).is_none() {
                        ordem.push(k);
                    }
                }
                Op::Tira(k) => {
                    if mapa.remove(&k).is_some() {
                        src.push_str(&format!("d = rmkey(d, {})\n", chave(k)));
                        ordem.retain(|&x| x != k);
                    }
                }
            }
        }
        src.push_str("n = numel(d)\nv = [values(d)...]\n");
        let it = roda(&src);
        let n = match it.variavel("n") { Some(Obj::Array(v)) => v.to_f64s().unwrap()[0], o => panic!("{o:?}") };
        prop_assert_eq!(n, mapa.len() as f64);
        let v = match it.variavel("v") { Some(Obj::Array(v)) => v.to_f64s().unwrap(), o => panic!("{o:?}") };
        let esperado: Vec<f64> = ordem.iter().map(|k| f64::from(mapa[k])).collect();
        prop_assert_eq!(v, esperado);
        for k in 0u8..8 {
            let tem = verdade(&format!("1\n{src}r = haskey(d, {})", chave(k)));
            prop_assert_eq!(tem, mapa.contains_key(&k));
            let g = num(&format!("1\n{src}r = get(d, {}, 1000)", chave(k)));
            prop_assert_eq!(g, vec![f64::from(*mapa.get(&k).unwrap_or(&1000))]);
        }
    }

    /// `dict(keys(d), values(d))` reconstrói `d` (mesma ordem), e `isequal` o confirma.
    #[test]
    fn prop_ida_e_volta(xs in proptest::collection::vec((-20i32..20, -9i32..9), 0..15)) {
        let ks: Vec<String> = xs.iter().map(|(k, _)| k.to_string()).collect();
        let vs: Vec<String> = xs.iter().map(|(_, v)| v.to_string()).collect();
        let src = format!(
            "d = dict({{{}}}, {{{}}})\ne = dict(keys(d), values(d))\nr = isequal(d, e)\n",
            ks.join(", "),
            vs.join(", ")
        );
        let it = roda(&src);
        prop_assert_eq!(it.variavel("d"), it.variavel("e"));
        prop_assert!(matches!(it.variavel("r"), Some(Obj::Array(Value::Logical(a))) if a.as_slice()[0]));
    }
}

/// O exemplo da §4.10 da especificação, executado como está escrito.
#[test]
fn exemplo_da_especificacao_executa_como_escrito() {
    let doc = include_str!("../../../docs/linguagem/04-valores.md").replace("\r\n", "\n");
    let secao = doc.split("## 4.10").nth(1).expect("§4.10");
    let bloco = secao.split("```\n").nth(1).expect("bloco de código");
    let mut it = Interpretador::new();
    let linhas: Vec<&str> = bloco.lines().collect();
    let (mut k, mut entradas) = (0, 0);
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

/// Respostas à mutação do código de dezembro (`--in-diff`, 2026-12-20): cada caso falharia com
/// um mutante sobrevivente da rodada.
#[test]
fn mutacao_dezembro_dicionarios() {
    // `Obj::tipo` diz "um dicionário" nas mensagens; `.campo` num dicionário sugere d["campo"].
    let (i, m) = erro("residue(dict({\"x\"}, {1}), 1)");
    assert_eq!(i, "chimalab:execucao:esperavaArray");
    assert!(m.contains("veio um dicionário"), "{m}");
    let m = erro("d = dict({\"x\"}, {1})\nd.x").1;
    assert!(m.contains("use d[\"x\"]"), "{m}");
    // Sugestão de chave: até 2 edições em textos com mais de 4 letras, 1 nos curtos.
    let m = erro("d = dict({\"abcde\"}, {1})\nd[\"abxye\"]").1;
    assert!(m.contains("você quis dizer \"abcde\""), "{m}");
    let m = erro("d = dict({\"ab\"}, {1})\nd[\"xy\"]").1;
    assert!(!m.contains("quis dizer"), "{m}");
    // Mensagens de aridade (faixa e número fixo) e de chave não escalar (com as dimensões).
    let m = erro("d = dict({\"x\"}, {1})\nget(d)").1;
    assert!(m.contains("aceita de 2 a 3 argumento"), "{m}");
    let m = erro("d = dict({\"x\"}, {1})\nhaskey(d)").1;
    assert!(m.contains("aceita 2 argumento"), "{m}");
    let m = erro("d = dict({\"x\"}, {1})\nd[[1 2; 3 4]] = 3").1;
    assert!(m.contains("veio 2×2"), "{m}");
    // Igualdade estrutural (`PartialEq`, usada pelo hospedeiro): mesma ordem e conteúdo.
    let a = obj("d = dict({\"x\", \"y\"}, {1, 2})", "d");
    assert_eq!(a, obj("d = dict({\"x\", \"y\"}, {1, 2})", "d"));
    assert_ne!(a, obj("d = dict({\"x\", \"y\"}, {1, 3})", "d"));
    assert_ne!(a, obj("d = dict({\"y\", \"x\"}, {2, 1})", "d"), "ordem diferente");
    assert_ne!(a, obj("d = dict({\"x\"}, {1})", "d"));
    match (obj("d = dict({}, {})", "d"), a) {
        (Obj::Dict(v), Obj::Dict(a)) => {
            assert!(v.is_empty());
            assert!(!a.is_empty());
        }
        o => panic!("{o:?}"),
    }
    // Exibição: até 20 entradas o dicionário aparece inteiro; com 21, resumido.
    let dic = |n: usize| {
        let ks: Vec<String> = (1..=n).map(|k| k.to_string()).collect();
        format!("d = dict({{{}}}, {{{}}})", ks.join(", "), ks.join(", "))
    };
    let t = console(&dic(20));
    assert!(
        !t.contains('⋮') && t.contains("10 => 10") && t.contains("20 => 20"),
        "{t}"
    );
    let t = console(&dic(21));
    assert!(t.contains('⋮') && !t.contains("10 => 10"), "{t}");
}
