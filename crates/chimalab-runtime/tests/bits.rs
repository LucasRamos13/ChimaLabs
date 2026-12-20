//! Operações de bits na linguagem (F020): `bitand`, `bitor`, `bitxor`, `bitcmp`, `bitshift`,
//! `bitget` e `bitset`. Oráculo: as operações de bits dos tipos nativos do Rust (`i8` a `u64`,
//! e `u64` com máscara de 53 bits para `double`).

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

/// Classe, forma e elementos (como i128) de `ans`.
fn ans(src: &str) -> (String, Vec<usize>, Vec<i128>) {
    match roda(src).variavel("ans") {
        Some(Obj::Array(Value::Int(d))) => (d.class().name().into(), d.dims().to_vec(), d.to_i128()),
        Some(Obj::Array(Value::Double(a))) => (
            "double".into(),
            a.dims().to_vec(),
            a.as_slice()
                .iter()
                .map(|&x| {
                    assert!(x.fract() == 0.0, "{src:?}: {x}");
                    x as i128
                })
                .collect(),
        ),
        o => panic!("{src:?}: {o:?}"),
    }
}

fn vals(src: &str) -> Vec<i128> {
    ans(src).2
}

const ARG: &str = "chimalab:execucao:argumentos";

/// Exemplos à mão: tabela-verdade, classes, complemento de dois, deslocamentos e posições.
#[test]
fn exemplos() {
    assert_eq!(vals("bitand(12, 10)"), [8]);
    assert_eq!(vals("bitor(12, 10)"), [14]);
    assert_eq!(vals("bitxor(12, 10)"), [6]);
    // Tabela-verdade com expansão: coluna × linha.
    assert_eq!(vals("bitand([0; 1], [0 1])"), [0, 0, 0, 1]);
    assert_eq!(vals("bitor([0; 1], [0 1])"), [0, 1, 1, 1]);
    assert_eq!(vals("bitxor([0; 1], [0 1])"), [0, 1, 1, 0]);
    // A classe inteira se impõe a um double.
    let (c, d, v) = ans("bitor(uint8([1 2 4]), 8)");
    assert_eq!((c.as_str(), d, v), ("uint8", vec![1, 3], vec![9, 10, 12]));
    assert_eq!(ans("bitand(3, int16(-1))").0, "int16");
    // Complemento de dois nas classes com sinal.
    assert_eq!(vals("bitxor(int8(-1), int8(5))"), [-6]);
    assert_eq!(vals("bitand(int8(-128), int8(-1))"), [-128]);
    assert_eq!(vals("bitcmp(int8(5))"), [-6]);
    assert_eq!(vals("bitcmp(uint8(0))"), [255]);
    assert_eq!(vals("bitcmp(uint64(0))"), [u64::MAX as i128]);
    assert_eq!(vals("bitcmp(int64(0))"), [-1]);
    assert_eq!(vals("bitcmp(0)"), [(1 << 53) - 1]);
    assert_eq!(vals("bitcmp(2^53 - 1)"), [0]);
    // Deslocamentos: à esquerda perde os bits que saem; à direita é aritmético com sinal.
    assert_eq!(vals("bitshift(1, [0 1 52 53 100])"), [1, 2, 1 << 52, 0, 0]);
    assert_eq!(vals("bitshift(2^53 - 1, 1)"), [(1 << 53) - 2]);
    assert_eq!(vals("bitshift(int8(64), 1)"), [-128]);
    assert_eq!(vals("bitshift(int8(100), 1)"), [-56]);
    assert_eq!(vals("bitshift(int8(-7), -1)"), [-4]);
    assert_eq!(vals("bitshift(int8(-7), -100)"), [-1]);
    assert_eq!(vals("bitshift(int8(7), -100)"), [0]);
    // Deslocamentos maiores que os 128 bits do cálculo interno.
    assert_eq!(vals("bitshift(int8(-7), [-200 -1e15 200 1e15])"), [-1, -1, 0, 0]);
    assert_eq!(vals("bitshift(5, [-200 1e15])"), [0, 0]);
    assert_eq!(vals("bitshift(uint8(255), [-9 -8 -7 8])"), [0, 0, 1, 0]);
    assert_eq!(vals("bitshift(uint64(1), 63)"), [1 << 63]);
    assert_eq!(vals("bitshift(int64(1), 63)"), [i64::MIN as i128]);
    assert_eq!(vals("bitshift([1 2 3], -1)"), [0, 1, 1]);
    // Posições: 1 é o bit menos significativo; o resultado tem a classe do valor.
    let (c, _, v) = ans("bitget(int8(-1), 1:8)");
    assert_eq!((c.as_str(), v), ("int8", vec![1; 8]));
    assert_eq!(vals("bitget(int8(-128), [1 7 8])"), [0, 0, 1]);
    assert_eq!(vals("bitget(10, 1:4)"), [0, 1, 0, 1]);
    assert_eq!(vals("bitget(2^53 - 1, 53)"), [1]);
    assert_eq!(vals("bitset(uint8(0), 8)"), [128]);
    assert_eq!(vals("bitset(int8(0), 8)"), [-128]);
    assert_eq!(vals("bitset(int8(-1), 8, 0)"), [127]);
    assert_eq!(vals("bitset(7, 2, 0)"), [5]);
    assert_eq!(vals("bitset(0, 1:3)"), [1, 2, 4]);
    assert_eq!(vals("bitset([1 1], 2, [0 1])"), [1, 3]);
    assert_eq!(vals("bitset(5, 1, true)"), [5]);
}

/// Bordas: vazios, lógicos e caracteres, −0, extremos de cada classe, N-D e expansão.
#[test]
fn bordas() {
    let (_, d, v) = ans("bitand([], [])");
    assert_eq!((d, v), (vec![0, 0], vec![]));
    assert_eq!(ans("bitand(zeros(0, 3), 1)").1, [0, 3]);
    assert_eq!(ans("bitcmp(uint8(zeros(2, 0)))").1, [2, 0]);
    assert_eq!(ans("bitshift(zeros(1, 0), 1)").1, [1, 0]);
    assert_eq!(ans("bitget(5, zeros(1, 0))").1, [1, 0]);
    // Lógicos e caracteres contam como double.
    assert_eq!(ans("bitor(true, false)"), ("double".into(), vec![1, 1], vec![1]));
    assert_eq!(vals("bitand('a', 255)"), [97]);
    assert_eq!(vals("bitor(-0, 0)"), [0]);
    // Extremos.
    assert_eq!(
        vals("bitand(int64(-9223372036854775807) - 1, int64(-1))"),
        [i64::MIN as i128]
    );
    assert_eq!(
        vals("bitxor(uint64(18446744073709551615), uint64(1))"),
        [(u64::MAX - 1) as i128]
    );
    assert_eq!(vals("bitor(2^53 - 1, 0)"), [(1 << 53) - 1]);
    assert_eq!(vals("bitand(uint16(65535), 65535)"), [65535]);
    assert_eq!(vals("bitand(int32(-1), -2147483648)"), [i32::MIN as i128]);
    // N-D com expansão.
    let (_, d, v) = ans("bitand(reshape(0:7, [2 2 2]), [1 2])");
    assert_eq!(d, [2, 2, 2]);
    assert_eq!(v, [0, 1, 2, 2, 0, 1, 2, 2]);
}

/// Cada erro com o identificador estável.
#[test]
fn erros() {
    for src in [
        "bitand(-1, 3)",
        "bitand(2.5, 3)",
        "bitand(NaN, 1)",
        "bitand(Inf, 1)",
        "bitand(2^53, 1)",
        "bitand(int8(1), 300)",
        "bitand(uint8(1), -1)",
        "bitcmp(-1)",
        "bitshift(1, 0.5)",
        "bitshift(1, 1e18)",
        "bitshift(1, -1e18)",
        "bitshift(1, NaN)",
        "bitshift(1, 1i)",
        "bitget(5, 0)",
        "bitget(5, 54)",
        "bitget(int8(5), 9)",
        "bitset(1, 2, 3)",
        "bitset(1, 2, -1)",
        "bitand(1)",
        "bitand(1, 2, 3)",
        "bitcmp(1, 2)",
        "bitset(1)",
        "bitset(1, 2, 1, 0)",
    ] {
        assert_eq!(erro(src).0, ARG, "{src}");
    }
    let (i, m) = erro("bitand(-1, 3)");
    assert_eq!(i, ARG);
    assert!(m.contains("não negativos até 2⁵³ − 1"), "{m}");
    let m = erro("bitand(int8(1), 300)").1;
    assert!(m.contains("de -128 a 127"), "{m}");
    let m = erro("bitget(int8(5), 9)").1;
    assert!(m.contains("fora de 1 a 8, a largura de int8"), "{m}");
    let m = erro("bitget(5, 54)").1;
    assert!(m.contains("fora de 1 a 53, a largura de double"), "{m}");
    let m = erro("bitand(2.5, 3)").1;
    assert!(m.contains("`bitand` em double"), "{m}");
    let m = erro("bitand(uint8(1), -1)").1;
    assert!(m.contains("`bitand` em uint8"), "{m}");
    let m = erro("bitset(1, 2, 1, 0)").1;
    assert!(m.contains("de 2 a 3"), "{m}");
    let m = erro("bitand(1)").1;
    assert!(m.contains("aceita 2 argumento"), "{m}");
    let (i, m) = erro("bitand(int8(1), uint8(1))");
    assert_eq!(i, "chimalab:execucao:classesIncompativeis");
    assert!(m.contains("int8 e uint8"), "{m}");
    for (src, quem) in [("bitand(1i, 1)", "um complexo"), ("bitcmp(single(1))", "single")] {
        let (i, m) = erro(src);
        assert_eq!(i, "chimalab:execucao:classeNaoSuportada", "{src}");
        assert!(m.ends_with(&format!("veio {quem}")), "{m}");
    }
    assert_eq!(
        erro("bitand([1 2], [1 2 3])").0,
        "chimalab:runtime:dimensoesIncompativeis"
    );
    assert_eq!(
        erro("bitset([1 2], 1, [1 1 1])").0,
        "chimalab:runtime:dimensoesIncompativeis"
    );
    assert_eq!(erro("bitand({1}, 1)").0, "chimalab:execucao:esperavaArray");
    assert_eq!(erro("bitcmp(sin)").0, "chimalab:execucao:funcaoComoValor");
}

/// Uma classe inteira, com o tipo nativo correspondente como oráculo.
macro_rules! contra_nativo {
    ($nome:ident, $t:ty, $u:ty, $classe:literal) => {
        proptest! {
            #[test]
            fn $nome(a in any::<$t>(), b in any::<$t>(), k in -70i32..70, p in 1u32..=<$t>::BITS) {
                let w = <$t>::BITS as i32;
                // Literais passam por double: acima de 2⁵³ o valor é montado como hi·2³² + lo
                // na aritmética exata da própria classe.
                let c = |x: $t| {
                    let x = i128::from(x);
                    if x.abs() < 1 << 53 {
                        format!("{}({x})", $classe)
                    } else {
                        let (hi, lo) = (x >> 32, x & 0xffff_ffff);
                        format!("({0}({hi}) * {0}(4294967296) + {0}({lo}))", $classe)
                    }
                };
                let um = |src: String| vals(&src)[0];
                prop_assert_eq!(um(format!("bitand({}, {})", c(a), c(b))), i128::from(a & b));
                prop_assert_eq!(um(format!("bitor({}, {})", c(a), c(b))), i128::from(a | b));
                prop_assert_eq!(um(format!("bitxor({}, {})", c(a), c(b))), i128::from(a ^ b));
                prop_assert_eq!(um(format!("bitcmp({})", c(a))), i128::from(!a));
                // À esquerda: bits que saem se perdem (como `wrapping_shl` dentro da largura);
                // à direita: `>>` do Rust (aritmético com sinal, lógico sem sinal).
                let esperado = if k >= w || k <= -w {
                    if k > 0 || a >= <$t>::default() { 0 } else { -1 }
                } else if k >= 0 {
                    i128::from(a.wrapping_shl(k as u32))
                } else {
                    i128::from(a >> (-k) as u32)
                };
                prop_assert_eq!(um(format!("bitshift({}, {k})", c(a))), esperado);
                let bit = (a as $u >> (p - 1)) & 1;
                prop_assert_eq!(um(format!("bitget({}, {p})", c(a))), i128::from(bit));
                let ligado = (a as $u | (1 as $u) << (p - 1)) as $t;
                let desligado = (a as $u & !((1 as $u) << (p - 1))) as $t;
                prop_assert_eq!(um(format!("bitset({}, {p})", c(a))), i128::from(ligado));
                prop_assert_eq!(um(format!("bitset({}, {p}, 0)", c(a))), i128::from(desligado));
            }
        }
    };
}

contra_nativo!(int8_contra_rust, i8, u8, "int8");
contra_nativo!(int16_contra_rust, i16, u16, "int16");
contra_nativo!(int32_contra_rust, i32, u32, "int32");
contra_nativo!(int64_contra_rust, i64, u64, "int64");
contra_nativo!(uint8_contra_rust, u8, u8, "uint8");
contra_nativo!(uint16_contra_rust, u16, u16, "uint16");
contra_nativo!(uint32_contra_rust, u32, u32, "uint32");
contra_nativo!(uint64_contra_rust, u64, u64, "uint64");

const M53: u64 = (1 << 53) - 1;

proptest! {
    /// `double`: inteiros de 53 bits contra `u64` com máscara.
    #[test]
    fn double_contra_rust(a in 0..=M53, b in 0..=M53, k in -60i32..60, p in 1u32..=53) {
        let um = |src: String| vals(&src)[0];
        prop_assert_eq!(um(format!("bitand({a}, {b})")), i128::from(a & b));
        prop_assert_eq!(um(format!("bitor({a}, {b})")), i128::from(a | b));
        prop_assert_eq!(um(format!("bitxor({a}, {b})")), i128::from(a ^ b));
        prop_assert_eq!(um(format!("bitcmp({a})")), i128::from(!a & M53));
        let esperado = match k {
            53.. | ..=-53 => 0,
            0.. => (a << k) & M53,
            _ => a >> -k,
        };
        prop_assert_eq!(um(format!("bitshift({a}, {k})")), i128::from(esperado));
        prop_assert_eq!(um(format!("bitget({a}, {p})")), i128::from((a >> (p - 1)) & 1));
        prop_assert_eq!(um(format!("bitset({a}, {p})")), i128::from(a | 1 << (p - 1)));
    }

    /// Identidades: De Morgan, xor como (a ou b) e não (a e b), ida e volta do deslocamento,
    /// e a soma dos bits ponderados reconstrói o valor.
    #[test]
    fn identidades(v in proptest::collection::vec(0..=M53, 1..6), b in 0..=M53, k in 0u32..20) {
        let lista = |xs: &[u64]| xs.iter().map(u64::to_string).collect::<Vec<_>>().join(" ");
        let a = format!("[{}]", lista(&v));
        let it = roda(&format!(
            "a = {a}\nb = {b}\n\
             d1 = bitcmp(bitand(a, b)) - bitor(bitcmp(a), bitcmp(b))\n\
             d2 = bitxor(a, b) - bitand(bitor(a, b), bitcmp(bitand(a, b)))\n\
             d3 = bitshift(bitshift(bitand(a, 2^(53 - {k}) - 1), {k}), -{k}) - bitand(a, 2^(53 - {k}) - 1)\n\
             d4 = sum(bitget(a', 1:53) .* 2.^(0:52), 2)' - a\n"
        ));
        for nome in ["d1", "d2", "d3", "d4"] {
            match it.variavel(nome) {
                Some(Obj::Array(Value::Double(x))) => {
                    prop_assert!(x.as_slice().iter().all(|&y| y == 0.0), "{} = {:?}", nome, x);
                }
                o => panic!("{nome}: {o:?}"),
            }
        }
    }
}
