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

/// Forma e elementos (coluna a coluna) de uma variável numérica ou lógica; de um complexo, as
/// partes reais.
fn var(it: &Interpretador, nome: &str) -> (Vec<usize>, Vec<f64>) {
    match it.variavel(nome) {
        Some(Obj::Array(Value::Complex(c))) => {
            (c.dims().to_vec(), c.as_slice().iter().map(|z| z.re).collect())
        }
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
}

/// Complexos: ordem pelo módulo e, no empate, pelo argumento em (−π, π]; igualdade exata nas
/// duas partes; parte imaginária nula vale como o real.
#[test]
fn complexos() {
    let it = roda("s, i = sort([3+4i, -5, 1i, NaN, 2, -1-0i, -1+0i])");
    assert_eq!(var(&it, "i").1, [3.0, 6.0, 7.0, 5.0, 1.0, 2.0, 4.0]);
    // Decrescente: NaN continua no fim; empates de módulo pelo argumento, invertido.
    let it = roda("s, i = sort([1i, NaN, -1i, 2], \"descend\")");
    assert_eq!(var(&it, "i").1, [4.0, 1.0, 3.0, 2.0]);
    // Ao longo de uma dimensão.
    let it = roda("s, i = sort([1i 2; -3 1], 2)");
    assert_eq!(var(&it, "i").1, [1.0, 2.0, 2.0, 1.0]);
    let it = roda("u, i, j = unique([1+1i, 2, 1+1i, 2+0i, NaN*1i, NaN*1i])");
    assert_eq!(var(&it, "i").1, [1.0, 2.0, 5.0, 6.0]);
    assert_eq!(var(&it, "j").1, [1.0, 2.0, 1.0, 2.0, 3.0, 4.0]);
    let it = roda("tf, loc = ismember([1i 2 3 -1i], [3 1i])");
    assert_eq!(var(&it, "loc").1, [2.0, 0.0, 1.0, 0.0]);
    // Complexo com parte imaginária nula é igual ao real, inclusive a inteiros.
    assert_eq!(ans("ismember(int64(2), [2+0i 3i])").1, [1.0]);
    assert_eq!(ans("ismember(conj(2 + 0i), 2)").1, [1.0]);
    assert_eq!(ans("intersect([1i 2 3+1i], [3+1i 1i])").0, [1, 2]);
    assert_eq!(ans("setdiff([1i 2], 2)").0, [1, 1]);
    assert_eq!(ans("union([1i 2], [2 -1i], \"stable\")").0, [1, 3]);
    assert_eq!(ans("unique([1i 2; 1i 2; 0 1], \"rows\")").0, [2, 2]);
    // −1 − 0i e −1 + 0i: mesma chave e vizinhos na ordem. (O literal -1-0i dá parte
    // imaginária +0; o −0 vem de `conj`, e a atribuição guarda −1 + 0i ao lado.)
    let it = roda("v = conj([-1+0i, 1i])\nv[3] = -1 + 0i\nu = unique(v)\ns, i = sort(v)");
    assert_eq!(var(&it, "u").0, [1, 2]);
    assert_eq!(var(&it, "i").1, [2.0, 1.0, 3.0]);
    // −0 na parte real (−1i é −0 − 1i) e na imaginária (conj de um array complexo).
    assert_eq!(ans("ismember(-1i, conj(1i))").1, [1.0]);
    assert_eq!(ans("ismember(conj([2+0i, 1i]), 2)").1, [1.0, 0.0]);
    // NaN numa só parte também nunca é igual (nem a si mesmo).
    assert_eq!(ans("unique([NaN + 1i, NaN + 1i, 1 + NaN*1i])").0, [1, 3]);
    assert_eq!(ans("ismember(NaN + 1i, NaN + 1i)").1, [0.0]);
}

/// Inteiros sem representação exata em double ficam num domínio de chaves próprio: 2⁵³ + 1
/// em int64 não é igual ao double cujos bits valem 2⁵³ + 1 (2⁻¹⁰²¹ + 2⁻¹⁰⁷³).
#[test]
fn chaves_de_inteiros_grandes_nao_colidem_com_bits_de_double() {
    assert_eq!(ans("ismember(int64(2)^53 + 1, 2^-1021 + 2^-1073)").1, [0.0]);
    assert_eq!(ans("ismember(int64(2)^53 + 1, int64(2)^53 + 1)").1, [1.0]);
    assert_eq!(ans("ismember(int64(2)^53, 2^53)").1, [1.0]);
}

/// Literal complexo exato (partes pequenas e inteiras: sem arredondamento).
fn complexo(re: i64, im: i64) -> String {
    format!("({re} + ({im})*1i)")
}

proptest! {
    /// `sort` de complexos: o resultado é a permutação dada pelos índices, com módulo não
    /// decrescente e, nos empates de módulo, argumento não decrescente; `unique` contra um
    /// `HashSet` das partes; `ismember` contra a busca linear.
    #[test]
    fn complexos_contra_oraculos(
        a in proptest::collection::vec((-3i64..4, -3i64..4), 1..12),
        b in proptest::collection::vec((-3i64..4, -3i64..4), 0..8),
    ) {
        let lit = |v: &[(i64, i64)]| format!("[{}]", v.iter().map(|&(r, i)| complexo(r, i)).collect::<Vec<_>>().join(", "));
        let (la, lb) = (lit(&a), lit(&b));
        let it = roda(&format!("s, i = sort({la})\nu = unique({la})\ntf, loc = ismember({la}, {lb})\n"));
        let idx: Vec<usize> = var(&it, "i").1.iter().map(|&x| x as usize - 1).collect();
        let mut vistos = idx.clone();
        vistos.sort_unstable();
        prop_assert_eq!(vistos, (0..a.len()).collect::<Vec<_>>());
        let z: Vec<(f64, f64)> = idx.iter().map(|&k| (a[k].0 as f64, a[k].1 as f64)).collect();
        if a.iter().all(|&(_, im)| im == 0) {
            // Todas as partes imaginárias nulas: o array é real, em ordem numérica.
            prop_assert!(z.windows(2).all(|w| w[0].0 <= w[1].0), "{:?}", z);
        } else {
            for w in z.windows(2) {
            let (m0, m1) = (w[0].0.hypot(w[0].1), w[1].0.hypot(w[1].1));
            prop_assert!(m0 <= m1, "{:?}", z);
            if m0 == m1 {
                prop_assert!(w[0].1.atan2(w[0].0) <= w[1].1.atan2(w[1].0), "{:?}", z);
            }
            }
        }
        let distintos: HashSet<(i64, i64)> = a.iter().copied().collect();
        prop_assert_eq!(var(&it, "u").1.len(), distintos.len());
        let loc: Vec<f64> = a
            .iter()
            .map(|x| b.iter().position(|y| y == x).map_or(0.0, |k| (k + 1) as f64))
            .collect();
        prop_assert_eq!(var(&it, "loc").1, loc);
    }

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

/// `sortrows` e `issorted` (F020).
#[test]
fn sortrows_e_issorted() {
    let it = roda("B, i = sortrows([3 1; 1 2; 3 0; 1 1])");
    assert_eq!(var(&it, "B").1, [1.0, 1.0, 3.0, 3.0, 1.0, 2.0, 0.0, 1.0]);
    assert_eq!(var(&it, "i"), (vec![4, 1], vec![4.0, 2.0, 3.0, 1.0]));
    // Só a coluna 1, decrescente: empates na ordem original (estável).
    assert_eq!(
        ans("sortrows([3 1; 1 2; 3 0; 1 1], -1)").1,
        [3.0, 3.0, 1.0, 1.0, 1.0, 0.0, 2.0, 1.0]
    );
    assert_eq!(
        ans("sortrows([3 1; 1 2; 3 0; 1 1], [1 -2])").1,
        [1.0, 1.0, 3.0, 3.0, 2.0, 1.0, 1.0, 0.0]
    );
    // "descend" inverte todas as colunas (as negativas voltam a crescer); NaN sempre no fim.
    let (_, v) = ans("sortrows([3 1; NaN 2; 1 0], \"descend\")");
    assert!(v[0] == 3.0 && v[1] == 1.0 && v[2].is_nan(), "{v:?}");
    assert_eq!(
        ans("sortrows([1 2; 1 1; 0 5], -2, \"descend\")").1,
        [1.0, 1.0, 0.0, 1.0, 2.0, 5.0]
    );
    assert_eq!(ans("sortrows([2 1; 1 2], \"ascend\")").1, [1.0, 2.0, 2.0, 1.0]);
    // Classes, complexos, vazios.
    match roda("B = sortrows([\"ba\"; \"ab\"; \"aa\"])").variavel("B") {
        Some(Obj::Array(Value::Char(c))) => assert_eq!(c.as_slice(), ['a', 'a', 'b', 'a', 'b', 'a']),
        o => panic!("{o:?}"),
    }
    assert_eq!(ans("sortrows([2i; -1; 1])").1, [1.0, -1.0, 0.0]);
    assert_eq!(ans("sortrows(int8([5 1; -3 2]))").1, [-3.0, 5.0, 2.0, 1.0]);
    assert_eq!(ans("sortrows(zeros(0, 3))").0, [0, 3]);
    assert_eq!(ans("sortrows([4 3 1])").1, [4.0, 3.0, 1.0]);
    // issorted.
    for (src, esperado) in [
        ("issorted([1 2 2 NaN])", 1.0),
        ("issorted([1; 2; 3])", 1.0),
        ("issorted([3 1])", 0.0),
        ("issorted([NaN 1])", 0.0),
        ("issorted([3 1 NaN], \"descend\")", 1.0),
        ("issorted([1 3], \"descend\")", 0.0),
        ("issorted([])", 1.0),
        ("issorted(5)", 1.0),
        ("issorted([1 2; 1 3; 2 0], \"rows\")", 1.0),
        ("issorted([1 2; 1 1], \"rows\")", 0.0),
        ("issorted([2 0; 1 9], \"rows\", \"descend\")", 1.0),
        ("issorted([1 2; 1 2], \"rows\")", 1.0),
        ("issorted([1i 2 -3])", 1.0),
        ("issorted(\"abc\")", 1.0),
    ] {
        assert_eq!(ans(src).1, [esperado], "{src}");
    }
    for src in [
        "sortrows([3 1; 1 2], 3)",
        "sortrows([3 1; 1 2], 0)",
        "sortrows([3 1; 1 2], 1.5)",
        "sortrows([3 1; 1 2], \"x\")",
        "sortrows(ones(2, 2, 2))",
        "sortrows([1 2], 1, 2, 3)",
        "issorted([1 2; 3 4])",
        "issorted([1 2], \"x\")",
        "issorted([1 2], 1)",
        "issorted(ones(2, 2, 2), \"rows\")",
    ] {
        assert_eq!(erro(src).0, ARG, "{src}");
    }
    let m = erro("sortrows([3 1; 1 2], 3)").1;
    assert!(m.contains("de 1 a 2 (negativo: decrescente), veio 3"), "{m}");
}

proptest! {
    /// `sortrows` contra `sort_by` estável do Rust com as colunas pedidas (sinal = sentido), e
    /// `issorted` do resultado; os índices reconstroem B a partir de A.
    #[test]
    fn sortrows_contra_rust(
        a in proptest::collection::vec(proptest::collection::vec(-2i64..3, 3), 1..10),
        cols in proptest::collection::vec((0usize..3, any::<bool>()), 1..4),
    ) {
        let ma = matriz(&a);
        let lc = cols
            .iter()
            .map(|&(c, d)| format!("{}{}", if d { "-" } else { "" }, c + 1))
            .collect::<Vec<_>>()
            .join(" ");
        let it = roda(&format!(
            "B, i = sortrows({ma}, [{lc}])\nok = isequal({ma}[i, :], B)\ntodas = issorted(sortrows({ma}), \"rows\")\n"
        ));
        let mut esperado = a.clone();
        esperado.sort_by(|x, y| {
            cols.iter()
                .map(|&(c, d)| if d { y[c].cmp(&x[c]) } else { x[c].cmp(&y[c]) })
                .find(|o| o.is_ne())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let (d, v) = var(&it, "B");
        let como: Vec<Vec<f64>> = esperado.iter().map(|r| r.iter().map(|&x| x as f64).collect()).collect();
        prop_assert_eq!(linhas(&d, &v), como);
        prop_assert_eq!(var(&it, "ok").1, vec![1.0]);
        prop_assert_eq!(var(&it, "todas").1, vec![1.0]);
    }
}
