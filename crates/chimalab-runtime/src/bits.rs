//! Operações de bits (F020): `bitand`, `bitor`, `bitxor`, `bitcmp`, `bitshift`, `bitget` e
//! `bitset`, elemento a elemento e com expansão de dimensões unitárias.
//!
//! Cada valor é visto como o padrão de bits da sua classe: inteiros com a largura da classe
//! (com sinal em complemento de dois) e `double` (também lógico e caractere) como inteiro
//! não negativo de 53 bits, exato em ponto flutuante. Bits que saem da largura se perdem.

use chimalab_lang::sintaxe::Node;

use crate::avaliador::{ErroExec, Obj, de_runtime, erro_em};
use crate::ops::broadcast_index;
use crate::value::{IntClass, IntData};
use crate::{Value, exibicao};

/// Nomes atendidos por este módulo.
pub const NOMES: &[&str] = &[
    "bitand", "bitor", "bitxor", "bitcmp", "bitshift", "bitget", "bitset",
];

/// Maior `double` aceito: 2⁵³ − 1 (53 bits, todos exatos).
const MAX_DOUBLE: i128 = (1 << 53) - 1;

/// `true` se `nome` é deste módulo.
pub fn atende(nome: &str) -> bool {
    NOMES.contains(&nome)
}

fn err(m: impl Into<String>, n: &Node) -> ErroExec {
    erro_em("chimalab:execucao:argumentos", m, n)
}

/// Classe em que os bits são vistos.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tipo {
    Int(IntClass),
    Double,
}

impl Tipo {
    fn largura(self) -> u32 {
        match self {
            Tipo::Int(c) => (c.max() - c.min() + 1).trailing_zeros(),
            Tipo::Double => 53,
        }
    }

    fn com_sinal(self) -> bool {
        matches!(self, Tipo::Int(c) if c.min() < 0)
    }

    fn mascara(self) -> u128 {
        (1u128 << self.largura()) - 1
    }

    /// Padrão de bits de `x` (complemento de dois na largura da classe).
    fn bits(self, x: i128) -> u128 {
        (x as u128) & self.mascara()
    }

    /// Valor de um padrão de bits (estende o sinal nas classes com sinal).
    fn valor(self, p: u128) -> i128 {
        let p = p & self.mascara();
        let w = self.largura();
        if self.com_sinal() && p >> (w - 1) == 1 {
            p as i128 - (1i128 << w)
        } else {
            p as i128
        }
    }

    fn nome(self) -> &'static str {
        match self {
            Tipo::Int(c) => c.name(),
            Tipo::Double => "double",
        }
    }
}

fn valor<'a>(o: &'a Obj, n: &Node) -> Result<&'a Value, ErroExec> {
    match o {
        Obj::Array(v) => Ok(v),
        _ => Err(crate::avaliador::nao_e_array(o, "argumento", n)),
    }
}

/// Tipo de um operando: inteiros têm a própria classe; `double`, lógico e caractere são
/// `double`. Complexos e `single` não têm padrão de bits definido aqui.
fn tipo_de(nome: &str, v: &Value, n: &Node) -> Result<Tipo, ErroExec> {
    match v {
        Value::Int(d) => Ok(Tipo::Int(d.class())),
        Value::Double(_) | Value::Logical(_) | Value::Char(_) => Ok(Tipo::Double),
        Value::Complex(_) | Value::Single(_) => Err(erro_em(
            "chimalab:execucao:classeNaoSuportada",
            format!(
                "`{nome}` aceita inteiros e double (inteiros não negativos até 2⁵³ − 1), veio {}",
                if v.is_complex() { "um complexo" } else { "single" }
            ),
            n,
        )),
    }
}

/// Tipo comum de dois operandos: um inteiro impõe a sua classe; duas classes inteiras
/// diferentes não se combinam.
fn tipo_comum(nome: &str, a: &Value, b: &Value, n: &Node) -> Result<Tipo, ErroExec> {
    match (tipo_de(nome, a, n)?, tipo_de(nome, b, n)?) {
        (Tipo::Int(x), Tipo::Int(y)) if x != y => Err(erro_em(
            "chimalab:execucao:classesIncompativeis",
            format!("`{nome}` entre {} e {}: converta um dos dois", x.name(), y.name()),
            n,
        )),
        (Tipo::Int(x), _) | (_, Tipo::Int(x)) => Ok(Tipo::Int(x)),
        _ => Ok(Tipo::Double),
    }
}

/// Elementos de `v` como inteiros do tipo `t`, conferindo que cada um é exato e cabe.
fn inteiros(nome: &str, v: &Value, t: Tipo, n: &Node) -> Result<Vec<i128>, ErroExec> {
    if let Value::Int(d) = v {
        // Mesma classe (conferido em `tipo_comum`).
        return Ok(d.to_i128());
    }
    let (min, max) = match t {
        Tipo::Int(c) => (c.min(), c.max()),
        Tipo::Double => (0, MAX_DOUBLE),
    };
    let faixa = match t {
        Tipo::Int(_) => format!("de {min} a {max}"),
        Tipo::Double => "não negativos até 2⁵³ − 1".to_string(),
    };
    v.to_f64s()
        .map_err(|e| de_runtime(e, n))?
        .into_iter()
        .map(|x| {
            if x.fract() == 0.0 && x >= min as f64 && x <= max as f64 {
                Ok(x as i128)
            } else {
                Err(err(
                    format!(
                        "`{nome}` em {}: os valores precisam ser inteiros {faixa}, veio {}",
                        t.nome(),
                        exibicao::numero(x)
                    ),
                    n,
                ))
            }
        })
        .collect()
}

/// Inteiros quaisquer (deslocamentos, posições e bits de `bitset`).
fn contagens(nome: &str, papel: &str, v: &Value, n: &Node) -> Result<Vec<i128>, ErroExec> {
    if v.is_complex() {
        return Err(err(format!("{papel} de `{nome}` é real"), n));
    }
    v.to_f64s()
        .map_err(|e| de_runtime(e, n))?
        .into_iter()
        .map(|x| {
            if x.fract() == 0.0 && x.abs() < 1e18 {
                Ok(x as i128)
            } else {
                Err(err(
                    format!(
                        "{papel} de `{nome}` precisa ser inteiro, veio {}",
                        exibicao::numero(x)
                    ),
                    n,
                ))
            }
        })
        .collect()
}

fn forma(nome: &str, dims: &[&[usize]], n: &Node) -> Result<Vec<usize>, ErroExec> {
    let mut out = dims[0].to_vec();
    for d in &dims[1..] {
        out = chimalab_array::broadcast_shape(&out, d).map_err(|_| {
            erro_em(
                "chimalab:runtime:dimensoesIncompativeis",
                format!(
                    "`{nome}`: dimensões incompatíveis {} e {}",
                    exibicao::tamanho(&out),
                    exibicao::tamanho(d)
                ),
                n,
            )
        })?;
    }
    Ok(out)
}

fn resultado(t: Tipo, dims: &[usize], v: Vec<i128>) -> Value {
    match t {
        Tipo::Int(c) => Value::Int(IntData::from_i128(c, dims, v)),
        #[allow(clippy::cast_precision_loss)] // até 2⁵³ − 1: exato
        Tipo::Double => Value::doubles(dims, v.into_iter().map(|x| x as f64).collect()),
    }
}

/// Deslocamento de `x` por `k` bits (positivo: à esquerda) no tipo `t`. À esquerda, os bits
/// que passam da largura se perdem; à direita, nas classes com sinal, o deslocamento é
/// aritmético (repete o bit de sinal, isto é, divide por 2ᵏ arredondando para baixo).
fn desloca(t: Tipo, x: i128, k: i128) -> i128 {
    let w = i128::from(t.largura());
    if k >= 0 {
        if k >= w {
            return 0;
        }
        t.valor(t.bits(x) << k)
    } else if -k >= w {
        if x < 0 { -1 } else { 0 }
    } else {
        // i128 >> é aritmético: dá o deslocamento com sinal e o lógico para não negativos.
        x >> -k
    }
}

/// Chama a função `nome` (já conferida com [`atende`]).
pub fn chama(nome: &'static str, pos: &[Obj], n: &Node) -> Result<Vec<Obj>, ErroExec> {
    let (min, max) = match nome {
        "bitcmp" => (1, 1),
        "bitset" => (2, 3),
        _ => (2, 2),
    };
    if pos.len() < min || pos.len() > max {
        let faixa = if min == max {
            min.to_string()
        } else {
            format!("de {min} a {max}")
        };
        return Err(err(
            format!("`{nome}` aceita {faixa} argumento(s), recebeu {}", pos.len()),
            n,
        ));
    }
    let a = valor(&pos[0], n)?;
    let um = |v: Value| Ok(vec![Obj::Array(v)]);
    match nome {
        "bitand" | "bitor" | "bitxor" => {
            let b = valor(&pos[1], n)?;
            let t = tipo_comum(nome, a, b, n)?;
            let (x, y) = (inteiros(nome, a, t, n)?, inteiros(nome, b, t, n)?);
            let dims = forma(nome, &[a.dims(), b.dims()], n)?;
            let (ia, ib) = (broadcast_index(a.dims(), &dims), broadcast_index(b.dims(), &dims));
            let op: fn(u128, u128) -> u128 = match nome {
                "bitand" => |p, q| p & q,
                "bitor" => |p, q| p | q,
                _ => |p, q| p ^ q,
            };
            let v = ia
                .iter()
                .zip(&ib)
                .map(|(&i, &j)| t.valor(op(t.bits(x[i]), t.bits(y[j]))))
                .collect();
            um(resultado(t, &dims, v))
        }
        "bitcmp" => {
            let t = tipo_de(nome, a, n)?;
            let v = inteiros(nome, a, t, n)?
                .into_iter()
                .map(|x| t.valor(!t.bits(x)))
                .collect();
            um(resultado(t, a.dims(), v))
        }
        "bitshift" => {
            let t = tipo_de(nome, a, n)?;
            let x = inteiros(nome, a, t, n)?;
            let kv = valor(&pos[1], n)?;
            let k = contagens(nome, "o deslocamento", kv, n)?;
            let dims = forma(nome, &[a.dims(), kv.dims()], n)?;
            let (ia, ik) = (
                broadcast_index(a.dims(), &dims),
                broadcast_index(kv.dims(), &dims),
            );
            let v = ia
                .iter()
                .zip(&ik)
                .map(|(&i, &j)| desloca(t, x[i], k[j]))
                .collect();
            um(resultado(t, &dims, v))
        }
        _ => {
            // bitget e bitset: posição 1 é o bit menos significativo.
            let t = tipo_de(nome, a, n)?;
            let x = inteiros(nome, a, t, n)?;
            let pv = valor(&pos[1], n)?;
            let p = contagens(nome, "a posição", pv, n)?;
            let w = i128::from(t.largura());
            if let Some(&q) = p.iter().find(|&&q| q < 1 || q > w) {
                return Err(err(
                    format!("posição {q} fora de 1 a {w}, a largura de {}", t.nome()),
                    n,
                ));
            }
            let bv = match pos.get(2) {
                Some(o) => {
                    let v = valor(o, n)?;
                    let b = contagens(nome, "o bit", v, n)?;
                    if b.iter().any(|&q| q != 0 && q != 1) {
                        return Err(err("o bit de `bitset` é 0 ou 1", n));
                    }
                    Some((v.dims().to_vec(), b))
                }
                None => None,
            };
            let mut ds: Vec<&[usize]> = vec![a.dims(), pv.dims()];
            if let Some((d, _)) = &bv {
                ds.push(d);
            }
            let dims = forma(nome, &ds, n)?;
            let (ia, ip) = (
                broadcast_index(a.dims(), &dims),
                broadcast_index(pv.dims(), &dims),
            );
            let ib = bv.as_ref().map(|(d, _)| broadcast_index(d, &dims));
            let v = (0..ia.len())
                .map(|k| {
                    let (bits, q) = (t.bits(x[ia[k]]), p[ip[k]] - 1);
                    if nome == "bitget" {
                        ((bits >> q) & 1) as i128
                    } else {
                        let novo = match (&bv, &ib) {
                            (Some((_, b)), Some(ib)) => b[ib[k]],
                            _ => 1,
                        };
                        t.valor((bits & !(1u128 << q)) | ((novo as u128) << q))
                    }
                })
                .collect();
            um(resultado(t, &dims, v))
        }
    }
}
