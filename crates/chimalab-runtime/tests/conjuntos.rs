//! Opções das funções de conjunto (F020): `"stable"` (ordem da primeira ocorrência) e `"rows"`
//! (cada linha é um elemento) em `unique`, `union`, `intersect`, `setdiff` e `ismember`.
//! Oráculos: `BTreeSet`/`HashSet` do Rust e a ordem da primeira ocorrência, feita à mão.

use std::collections::{BTreeSet, HashMap, HashSet};

use chimalab_runtime::{Interpretador, Obj, Value};
use proptest::prelude::*;

fn roda(src: &str) -> Interpretador {
    let mut it = Interpretador::new();
    let r = it.executa(src);
    assert!(r.erro.is_none(), "{src:?}: {}", r.erro.unwrap());
    it
}

fn erro(src: &str) -> (String, String) {
    let mut it = Interpretador::new();
    let e = it
        .executa(src)
        .erro
        .unwrap_or_else(|| panic!("{src:?} deveria falhar"));
    (e.id, e.mensagem)
}

/// Forma e elementos (coluna a coluna) de uma variável numérica ou lógica.
fn var(it: &Interpretador, nome: &str) -> (Vec<usize>, Vec<f64>) {
    match it.variavel(nome) {
        Some(Obj::Array(v)) => (v.dims().to_vec(), v.to_f64s().unwrap()),
        o => panic!("{nome}: {o:?}"),
    }
}

fn ans(src: &str) -> (Vec<usize>, Vec<f64>) {
    var(&roda(&format!("r = {src}")), "r")
}

/// Linhas de uma matriz k×c dada coluna a coluna.
fn linhas(d: &[usize], v: &[f64]) -> Vec<Vec<f64>> {
    (0..d[0])
        .map(|r| (0..d[1]).map(|c| v[r + c * d[0]]).collect())
        .collect()
}

/// Literal de matriz com estas linhas.
fn matriz(rs: &[Vec<i64>]) -> String {
    let l: Vec<String> = rs
        .iter()
        .map(|r| r.iter().map(i64::to_string).collect::<Vec<_>>().join(" "))
        .collect();
    format!("[{}]", l.join("; "))
}

fn lista(v: &[i64]) -> String {
    format!("[{}]", v.iter().map(i64::to_string).collect::<Vec<_>>().join(" "))
}

/// Primeira ocorrência de cada valor, na ordem de aparição.
fn estavel<T: Clone + Eq + std::hash::Hash>(v: &[T]) -> Vec<T> {
    let mut visto = HashSet::new();
    v.iter().filter(|x| visto.insert((*x).clone())).cloned().collect()
}

const ARG: &str = "chimalab:execucao:argumentos";

#[test]
fn exemplos_stable() {
    let it = roda("u, i, j = unique([3 1 3 2 1], \"stable\")");
    assert_eq!(var(&it, "u"), (vec![1, 3], vec![3.0, 1.0, 2.0]));
    assert_eq!(var(&it, "i").1, [1.0, 2.0, 4.0]);
    assert_eq!(var(&it, "j").1, [1.0, 2.0, 1.0, 3.0, 2.0]);
    // "sorted" é o padrão, e pode ser escrito.
    assert_eq!(ans("unique([3 1 3], \"sorted\")").1, [1.0, 3.0]);
    assert_eq!(
        ans("union([3 1 2], [5 1 0], \"stable\")").1,
        [3.0, 1.0, 2.0, 5.0, 0.0]
    );
    assert_eq!(ans("intersect([5 3 1 3], [1 3], \"stable\")").1, [3.0, 1.0]);
    assert_eq!(ans("setdiff([5 3 1], [1], \"stable\")").1, [5.0, 3.0]);
    // NaN: cada um distinto, na própria posição; fica na diferença, nunca na interseção.
    let (_, v) = ans("unique([NaN 2 NaN 1], \"stable\")");
    assert!(
        v[0].is_nan() && v[2].is_nan() && v[1] == 2.0 && v[3] == 1.0,
        "{v:?}"
    );
    let (_, v) = ans("setdiff([5 NaN 1], [1], \"stable\")");
    assert!(v[0] == 5.0 && v[1].is_nan() && v.len() == 2, "{v:?}");
    assert_eq!(ans("intersect([NaN 1], [NaN 1], \"stable\")").1, [1.0]);
    // Coluna continua coluna.
    assert_eq!(ans("unique([2; 1; 2], \"stable\")").0, [2, 1]);
}

#[test]
fn exemplos_rows() {
    let it = roda("u, i, j = unique([1 2; 3 4; 1 2; 0 9], \"rows\")");
    assert_eq!(var(&it, "u"), (vec![3, 2], vec![0.0, 1.0, 3.0, 9.0, 2.0, 4.0]));
    assert_eq!(var(&it, "i"), (vec![3, 1], vec![4.0, 1.0, 2.0]));
    assert_eq!(var(&it, "j"), (vec![4, 1], vec![2.0, 3.0, 2.0, 1.0]));
    // Com "stable" (a ordem das opções é livre).
    let it = roda("u, i, j = unique([1 2; 3 4; 1 2; 0 9], \"stable\", \"rows\")");
    assert_eq!(var(&it, "u").1, [1.0, 3.0, 0.0, 2.0, 4.0, 9.0]);
    assert_eq!(var(&it, "j").1, [1.0, 2.0, 1.0, 3.0]);
    // Ordem lexicográfica: a segunda coluna desempata.
    assert_eq!(
        ans("unique([1 3; 1 2; 0 5], \"rows\")").1,
        [0.0, 1.0, 1.0, 5.0, 2.0, 3.0]
    );
    let it = roda("tf, loc = ismember([1 2; 5 5; 3 4], [3 4; 1 2; 1 2], \"rows\")");
    assert_eq!(var(&it, "tf"), (vec![3, 1], vec![1.0, 0.0, 1.0]));
    assert_eq!(var(&it, "loc").1, [2.0, 0.0, 1.0]);
    assert_eq!(
        ans("union([1 2; 3 4], [3 4; 0 0], \"rows\")").1,
        [0.0, 1.0, 3.0, 0.0, 2.0, 4.0]
    );
    assert_eq!(
        ans("union([3 4; 1 2], [0 0; 3 4], \"rows\", \"stable\")").1,
        [3.0, 1.0, 0.0, 4.0, 2.0, 0.0]
    );
    assert_eq!(
        ans("intersect([3 4; 1 2; 5 6], [1 2; 3 4], \"rows\")").1,
        [1.0, 3.0, 2.0, 4.0]
    );
    assert_eq!(
        ans("setdiff([3 4; 1 2; 5 6], [1 2], \"rows\")").1,
        [3.0, 5.0, 4.0, 6.0]
    );
}

#[test]
fn bordas() {
    // Linha com NaN: nunca igual a outra (nem a ela mesma); ordenada depois das sem NaN.
    let (d, v) = ans("unique([NaN 1; 0 0; NaN 1], \"rows\")");
    assert_eq!(d, [3, 2]);
    assert_eq!(&v[..1], &[0.0]);
    assert!(v[1].is_nan() && v[2].is_nan());
    assert_eq!(ans("ismember([NaN 1], [NaN 1], \"rows\")").1, [0.0]);
    let (d, v) = ans("setdiff([1 2; 3 4; NaN 1], [3 4], \"rows\")");
    assert_eq!(d, [2, 2]);
    assert!(v[0] == 1.0 && v[1].is_nan(), "{v:?}");
    assert_eq!(
        ans("intersect([NaN 1; 2 2], [NaN 1; 2 2], \"rows\")").1,
        [2.0, 2.0]
    );
    // −0 e 0 são iguais.
    assert_eq!(ans("unique([0 1; -0 1], \"rows\")").0, [1, 2]);
    // Vazios e colunas nulas.
    let it = roda("u, i, j = unique(zeros(0, 2), \"rows\")");
    assert_eq!(var(&it, "u").0, [0, 2]);
    assert_eq!(var(&it, "i").0, [0, 1]);
    assert_eq!(var(&it, "j").0, [0, 1]);
    assert_eq!(ans("unique(zeros(3, 0), \"rows\")").0, [1, 0]);
    assert_eq!(ans("ismember(zeros(0, 2), [1 2], \"rows\")").0, [0, 1]);
    assert_eq!(ans("ismember([1 2], [], \"rows\")").1, [0.0]);
    assert_eq!(ans("intersect([], [1 2], \"rows\")").0, [0, 2]);
    assert_eq!(ans("union([], [1 2; 1 2], \"rows\")").0, [1, 2]);
    assert_eq!(ans("setdiff([1 2], [], \"rows\")").0, [1, 2]);
    assert_eq!(ans("unique([], \"stable\")").0, [0, 1]);
    // Uma coluna: "rows" é o unique comum, em coluna.
    assert_eq!(ans("unique([2; 1; 2], \"rows\")"), (vec![2, 1], vec![1.0, 2.0]));
    // Classes: inteiros exatos acima de 2⁵³, texto e mistura com double.
    // 2⁵³ e 2⁵³ + 1 em int64 (o literal 2^53 + 1 vira 2⁵³ em double; o + 1 é em int64): duas
    // linhas distintas, que um double confundiria.
    match roda("u = unique(int64([2^53, 0; 2^53, 0]) + int64([1 0; 0 0]), \"rows\")").variavel("u") {
        Some(Obj::Array(Value::Int(i))) => {
            assert_eq!(i.dims(), [2, 2]);
            assert_eq!(i.to_i128(), [1 << 53, (1 << 53) + 1, 0, 0]);
        }
        o => panic!("{o:?}"),
    }
    match roda("u = unique([\"ab\"; \"ab\"; \"ba\"], \"rows\")").variavel("u") {
        Some(Obj::Array(Value::Char(c))) => assert_eq!(c.dims(), [2, 2]),
        o => panic!("{o:?}"),
    }
    match roda("u = union(int8([1 2]), [3 4], \"rows\")").variavel("u") {
        Some(Obj::Array(Value::Int(i))) => assert_eq!(i.to_i128(), [1, 3, 2, 4]),
        o => panic!("{o:?}"),
    }
    assert_eq!(ans("ismember(int8([1 2]), [1 2], \"rows\")").1, [1.0]);
}

#[test]
fn erros() {
    for src in [
        "unique([1 2], \"bla\")",
        "unique([1 2], 1)",
        "unique([1 2], \"stable\", \"sorted\")",
        "unique([1 2], \"rows\", \"rows\")",
        "ismember(1, 1, \"stable\")",
        "union(1, 2, \"rows\", \"stable\", \"x\")",
        "unique(ones(2, 2, 2), \"rows\")",
        "ismember(ones(2, 2, 2), 1, \"rows\")",
        "union(ones(2, 2, 2), 1, \"rows\")",
    ] {
        assert_eq!(erro(src).0, ARG, "{src}");
    }
    let m = erro("unique([1 2], \"bla\")").1;
    assert!(
        m.contains("\"stable\", \"sorted\" e \"rows\", veio \"bla\""),
        "{m}"
    );
    let m = erro("ismember(1, 1, \"stable\")").1;
    assert!(m.contains("só aceita a opção \"rows\""), "{m}");
    let m = erro("unique([1 2], \"stable\", \"sorted\")").1;
    assert!(m.contains("\"sorted\" conflita"), "{m}");
    let m = erro("unique(ones(2, 2, 2), \"rows\")").1;
    assert!(m.contains("2-D, veio 2×2×2"), "{m}");
    for src in [
        "union([1 2], [1 2 3], \"rows\")",
        "intersect([1 2], [1 2 3], \"rows\")",
        "ismember([1 2], [1 2 3], \"rows\")",
    ] {
        let (i, m) = erro(src);
        assert_eq!(i, "chimalab:runtime:dimensoesIncompativeis", "{src}");
        assert!(m.contains("2 e 3 colunas"), "{m}");
    }
    assert_eq!(
        erro("unique([1i 2], \"rows\")").0,
        "chimalab:execucao:classeNaoSuportada"
    );
}

proptest! {
    /// "stable" contra a primeira ocorrência; `u[j]` reconstrói o vetor e `v[i]` é `u`.
    #[test]
    fn stable_contra_primeira_ocorrencia(
        a in proptest::collection::vec(-4i64..5, 0..12),
        b in proptest::collection::vec(-4i64..5, 0..12),
    ) {
        let (la, lb) = (lista(&a), lista(&b));
        let it = roda(&format!(
            "u, i, j = unique({la}, \"stable\")\nok1 = isequal({la}[i], u)\nok2 = isequal(u[j], {la})\n\
             un = union({la}, {lb}, \"stable\")\nie = intersect({la}, {lb}, \"stable\")\n\
             sd = setdiff({la}, {lb}, \"stable\")\n"
        ));
        let f = |v: Vec<i64>| v.into_iter().map(|x| x as f64).collect::<Vec<_>>();
        prop_assert_eq!(var(&it, "u").1, f(estavel(&a)));
        if !a.is_empty() {
            prop_assert_eq!(var(&it, "ok1").1, vec![1.0]);
            prop_assert_eq!(var(&it, "ok2").1, vec![1.0]);
        }
        let junto: Vec<i64> = a.iter().chain(&b).copied().collect();
        prop_assert_eq!(var(&it, "un").1, f(estavel(&junto)));
        let sb: HashSet<i64> = b.iter().copied().collect();
        prop_assert_eq!(var(&it, "ie").1, f(estavel(&a).into_iter().filter(|x| sb.contains(x)).collect()));
        prop_assert_eq!(var(&it, "sd").1, f(estavel(&a).into_iter().filter(|x| !sb.contains(x)).collect()));
    }

    /// "rows" contra `BTreeSet<Vec<i64>>` (ordem lexicográfica) e `HashMap` (primeira posição).
    #[test]
    fn rows_contra_btreeset(
        a in proptest::collection::vec(proptest::collection::vec(-2i64..3, 3), 1..10),
        b in proptest::collection::vec(proptest::collection::vec(-2i64..3, 3), 1..10),
        estavel_ in any::<bool>(),
    ) {
        let (ma, mb) = (matriz(&a), matriz(&b));
        let op = if estavel_ { ", \"stable\"" } else { "" };
        let it = roda(&format!(
            "u, i, j = unique({ma}, \"rows\"{op})\nok1 = isequal({ma}[i, :], u)\nok2 = isequal(u[j, :], {ma})\n\
             tf, loc = ismember({ma}, {mb}, \"rows\")\nun = union({ma}, {mb}, \"rows\"{op})\n\
             ie = intersect({ma}, {mb}, \"rows\"{op})\nsd = setdiff({ma}, {mb}, \"rows\"{op})\n"
        ));
        let como = |v: Vec<Vec<i64>>| v.into_iter().map(|r| r.into_iter().map(|x| x as f64).collect()).collect::<Vec<Vec<f64>>>();
        let ordena = |v: Vec<Vec<i64>>| if estavel_ { estavel(&v) } else { v.into_iter().collect::<BTreeSet<_>>().into_iter().collect() };
        let (d, u) = var(&it, "u");
        prop_assert_eq!(linhas(&d, &u), como(ordena(a.clone())));
        prop_assert_eq!(var(&it, "ok1").1, vec![1.0]);
        prop_assert_eq!(var(&it, "ok2").1, vec![1.0]);
        let mut primeiro = HashMap::new();
        for (k, r) in b.iter().enumerate() {
            primeiro.entry(r.clone()).or_insert(k + 1);
        }
        let loc: Vec<f64> = a.iter().map(|r| primeiro.get(r).map_or(0.0, |&k| k as f64)).collect();
        prop_assert_eq!(var(&it, "loc").1, loc.clone());
        prop_assert_eq!(var(&it, "tf").1, loc.iter().map(|&k| f64::from(u8::from(k > 0.0))).collect::<Vec<_>>());
        let junto: Vec<Vec<i64>> = a.iter().chain(&b).cloned().collect();
        let (d, v) = var(&it, "un");
        prop_assert_eq!(linhas(&d, &v), como(ordena(junto)));
        let sb: HashSet<Vec<i64>> = b.iter().cloned().collect();
        let (d, v) = var(&it, "ie");
        prop_assert_eq!(linhas(&d, &v), como(ordena(a.clone()).into_iter().filter(|r| sb.contains(r)).collect()));
        let (d, v) = var(&it, "sd");
        prop_assert_eq!(linhas(&d, &v), como(ordena(a.clone()).into_iter().filter(|r| !sb.contains(r)).collect()));
    }
}
