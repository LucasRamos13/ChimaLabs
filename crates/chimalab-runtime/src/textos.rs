//! Funções de texto na linguagem (resposta 54.A): caixa, espaços, troca, prefixo, sufixo,
//! busca e conversão para número. Um texto é um vetor linha de caracteres (DT-34), com um
//! escalar Unicode por elemento (DT-06, resposta 56.A).

use chimalab_array::NdArray;
use chimalab_lang::sintaxe::Node;

use crate::Value;
use crate::avaliador::{ErroExec, Obj, erro_em};
use crate::exibicao;

/// Nomes atendidos por este módulo.
pub const NOMES: &[&str] = &[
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
];

/// `true` se `nome` é deste módulo.
pub fn atende(nome: &str) -> bool {
    NOMES.contains(&nome)
}

fn err(m: impl Into<String>, n: &Node) -> ErroExec {
    erro_em("chimalab:execucao:argumentos", m, n)
}

/// O texto de uma linha em `o` (vazio de qualquer forma vale como texto vazio).
fn texto(nome: &str, o: &Obj, papel: &str, n: &Node) -> Result<Vec<char>, ErroExec> {
    match o {
        Obj::Array(Value::Char(a)) => {
            let d = a.dims();
            if d.len() == 2 && (d[0] == 1 || a.as_slice().is_empty()) {
                Ok(a.as_slice().to_vec())
            } else {
                Err(erro_em(
                    "chimalab:runtime:dimensoesIncompativeis",
                    format!(
                        "{papel} de `{nome}` precisa ser um texto de uma linha, veio {}",
                        exibicao::tamanho(d)
                    ),
                    n,
                ))
            }
        }
        Obj::Array(v) => Err(err(
            format!(
                "{papel} de `{nome}` precisa ser um texto, veio {}",
                v.class().name()
            ),
            n,
        )),
        o => Err(err(
            format!("{papel} de `{nome}` precisa ser um texto, veio {}", o.tipo()),
            n,
        )),
    }
}

fn linha(c: Vec<char>) -> Value {
    let k = c.len();
    Value::Char(NdArray::from_shape_vec(&[1, k], c).expect("forma"))
}

fn logico(b: bool) -> Value {
    Value::Logical(NdArray::filled_nd(&[1, 1], b))
}

/// Posição da primeira ocorrência de `p` em `s` a partir de `de`.
fn acha(s: &[char], p: &[char], de: usize) -> Option<usize> {
    if p.len() > s.len() {
        return None;
    }
    (de..=s.len() - p.len()).find(|&i| s[i..i + p.len()] == *p)
}

/// Número de um texto: decimal com sinal e expoente opcionais, `Inf`, `-Inf` e `NaN` (sem
/// distinguir maiúsculas), com espaços nas pontas. Qualquer outra coisa dá NaN.
fn para_numero(s: &str) -> f64 {
    let t = s.trim();
    let corpo = t.strip_prefix(['+', '-']).unwrap_or(t);
    let especial = ["inf", "infinity", "nan"]
        .iter()
        .any(|e| corpo.eq_ignore_ascii_case(e));
    // `str::parse` aceita também "infinity" e "nan" em qualquer caixa; os dígitos precisam de
    // ao menos um algarismo e só dos caracteres de um decimal.
    let decimal = corpo.chars().any(|c| c.is_ascii_digit())
        && corpo
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !(especial || decimal) {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// Chama a função `nome` (já conferida com [`atende`]).
pub fn chama(nome: &'static str, pos: &[Obj], n: &Node) -> Result<Vec<Obj>, ErroExec> {
    let (min, max) = match nome {
        "replace" => (3, 3),
        "startswith" | "endswith" | "contains" => (2, 2),
        "split" | "join" | "format" => (1, 2),
        _ => (1, 1),
    };
    if pos.len() < min || pos.len() > max {
        let k = if min == max {
            min.to_string()
        } else {
            format!("{min} ou {max}")
        };
        return Err(err(
            format!("`{nome}` aceita {k} argumento(s), recebeu {}", pos.len()),
            n,
        ));
    }
    if let Obj::Lista(l) = &pos[0]
        && !matches!(nome, "split" | "join")
    {
        return por_elemento(nome, l, &pos[1..], n);
    }
    let r = match nome {
        // O mesmo formatador das f-strings: `format(x, ".2f")` é `f"{x:.2f}"`.
        "format" | "str" => {
            let spec = match pos.get(1) {
                Some(o) => Some(texto(nome, o, "o formato", n)?.into_iter().collect::<String>()),
                None => None,
            };
            let t = exibicao::em_fstring(&pos[0], spec.as_deref())
                .map_err(|m| erro_em("chimalab:execucao:formatoInvalido", m, n))?;
            linha(t.chars().collect())
        }
        // O texto inteiro, não caractere a caractere: o Unicode tem regras de contexto (o sigma
        // final vira `ς`).
        "upper" | "lower" => {
            let s: String = texto(nome, &pos[0], "o argumento", n)?.into_iter().collect();
            let t = if nome == "upper" {
                s.to_uppercase()
            } else {
                s.to_lowercase()
            };
            linha(t.chars().collect())
        }
        "strip" => {
            let s = texto(nome, &pos[0], "o argumento", n)?;
            let i = s.iter().position(|c| !c.is_whitespace()).unwrap_or(s.len());
            let f = s.iter().rposition(|c| !c.is_whitespace()).map_or(i, |f| f + 1);
            linha(s[i..f].to_vec())
        }
        "replace" => {
            let s = texto(nome, &pos[0], "o texto", n)?;
            let de = texto(nome, &pos[1], "o trecho procurado", n)?;
            let para = texto(nome, &pos[2], "o trecho novo", n)?;
            if de.is_empty() {
                return Err(err("o trecho procurado de `replace` não pode ser vazio", n));
            }
            let mut out = Vec::with_capacity(s.len());
            let mut i = 0;
            while let Some(j) = acha(&s, &de, i) {
                out.extend_from_slice(&s[i..j]);
                out.extend_from_slice(&para);
                i = j + de.len();
            }
            out.extend_from_slice(&s[i..]);
            linha(out)
        }
        "startswith" | "endswith" | "contains" => {
            let s = texto(nome, &pos[0], "o texto", n)?;
            let p = texto(nome, &pos[1], "o trecho", n)?;
            logico(match nome {
                "startswith" => s.starts_with(&p),
                "endswith" => s.ends_with(&p),
                _ => acha(&s, &p, 0).is_some(),
            })
        }
        "split" => {
            let s = texto(nome, &pos[0], "o texto", n)?;
            let partes: Vec<Vec<char>> = match pos.get(1) {
                // Sem separador: blocos de espaço em branco separam e as pontas não contam.
                None => s
                    .split(|c| c.is_whitespace())
                    .filter(|p| !p.is_empty())
                    .map(<[char]>::to_vec)
                    .collect(),
                Some(o) => {
                    let sep = texto(nome, o, "o separador", n)?;
                    if sep.is_empty() {
                        return Err(err("o separador de `split` não pode ser vazio", n));
                    }
                    let mut out = Vec::new();
                    let mut i = 0;
                    while let Some(j) = acha(&s, &sep, i) {
                        out.push(s[i..j].to_vec());
                        i = j + sep.len();
                    }
                    out.push(s[i..].to_vec());
                    out
                }
            };
            return Ok(vec![Obj::lista(
                partes.into_iter().map(|p| Obj::Array(linha(p))).collect(),
            )]);
        }
        "join" => {
            let Obj::Lista(l) = &pos[0] else {
                return Err(err(
                    format!(
                        "o primeiro argumento de `join` é uma lista de textos, veio {}",
                        match &pos[0] {
                            Obj::Array(v) => v.class().name(),
                            o => o.tipo(),
                        }
                    ),
                    n,
                ));
            };
            let sep = match pos.get(1) {
                Some(o) => texto(nome, o, "o separador", n)?,
                None => Vec::new(),
            };
            let mut out = Vec::new();
            for (k, x) in l.as_slice().iter().enumerate() {
                if k > 0 {
                    out.extend_from_slice(&sep);
                }
                out.extend(texto(nome, x, &format!("o elemento {}", k + 1), n)?);
            }
            linha(out)
        }
        _ => {
            let s: String = texto(nome, &pos[0], "o argumento", n)?.into_iter().collect();
            Value::scalar(para_numero(&s))
        }
    };
    Ok(vec![Obj::Array(r)])
}

/// A função aplicada a cada texto de uma lista (os outros argumentos iguais para todos). Textos
/// voltam numa lista da mesma forma; lógicos e números, num array da mesma forma (serve de
/// máscara: `c[startswith(c, "a")]`).
fn por_elemento(nome: &'static str, l: &NdArray<Obj>, resto: &[Obj], n: &Node) -> Result<Vec<Obj>, ErroExec> {
    let mut saidas = Vec::with_capacity(l.numel());
    for (k, x) in l.as_slice().iter().enumerate() {
        if matches!(x, Obj::Lista(_)) {
            return Err(err(
                format!(
                    "`{nome}` sobre uma lista pede textos; o elemento {} é uma lista",
                    k + 1
                ),
                n,
            ));
        }
        let mut args = Vec::with_capacity(resto.len() + 1);
        args.push(x.clone());
        args.extend_from_slice(resto);
        let mut r = chama(nome, &args, n).map_err(|mut e| {
            e.mensagem = format!("elemento {}: {}", k + 1, e.mensagem);
            e
        })?;
        saidas.push(r.pop().expect("uma saída"));
    }
    let dims = l.dims();
    Ok(vec![match nome {
        "startswith" | "endswith" | "contains" => {
            let v = saidas
                .iter()
                .map(|o| matches!(o, Obj::Array(Value::Logical(a)) if a.as_slice()[0]))
                .collect();
            Obj::Array(Value::Logical(NdArray::from_shape_vec(dims, v).expect("forma")))
        }
        "str2double" => {
            let v = saidas
                .iter()
                .map(|o| match o {
                    Obj::Array(Value::Double(a)) => a.as_slice()[0],
                    _ => unreachable!("str2double dá um double"),
                })
                .collect();
            Obj::Array(Value::Double(NdArray::from_shape_vec(dims, v).expect("forma")))
        }
        _ => Obj::Lista(NdArray::from_shape_vec(dims, saidas).expect("forma")),
    }])
}
