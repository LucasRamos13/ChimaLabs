//! Funções de listas e registros (DT-41, F009): `record`, `fields`, `isfield`, `rmfield`,
//! `islist` e `isrecord`. A forma (`numel`, `size`…), `class`, `isequal` e `whos` de listas e
//! registros ficam em `embutidas.rs`, junto com os dos arrays.

use chimalab_array::NdArray;
use chimalab_lang::sintaxe::Node;

use crate::Value;
use crate::avaliador::{ErroExec, Obj, Registro, erro_em};

/// Nomes atendidos por este módulo.
pub const NOMES: &[&str] = &["record", "fields", "isfield", "rmfield", "islist", "isrecord"];

/// `true` se `nome` é deste módulo.
pub fn atende(nome: &str) -> bool {
    NOMES.contains(&nome)
}

fn err(m: impl Into<String>, n: &Node) -> ErroExec {
    erro_em("chimalab:execucao:argumentos", m, n)
}

fn logico(b: bool) -> Obj {
    Obj::Array(Value::Logical(NdArray::filled_nd(&[1, 1], b)))
}

/// Texto de uma linha em `o`, se for um.
fn texto(o: &Obj) -> Option<String> {
    match o {
        Obj::Array(Value::Char(t)) if t.dims().len() == 2 && (t.dims()[0] <= 1 || t.numel() == 0) => {
            Some(t.as_slice().iter().collect())
        }
        _ => None,
    }
}

fn registro<'a>(nome: &str, o: &'a Obj, n: &Node) -> Result<&'a Registro, ErroExec> {
    match o {
        Obj::Registro(r) => Ok(r),
        o => Err(err(format!("`{nome}` recebe um registro, veio {}", o.tipo()), n)),
    }
}

/// Chama a função `nome` (já conferida com [`atende`]).
pub fn chama(
    nome: &'static str,
    pos: Vec<Obj>,
    nomeados: Vec<(String, Obj)>,
    n: &Node,
) -> Result<Vec<Obj>, ErroExec> {
    if nome == "record" {
        if !pos.is_empty() {
            return Err(err(
                "`record` recebe só argumentos nomeados: record(nome=\"Ana\", idade=30)",
                n,
            ));
        }
        let mut r = Registro::new();
        for (k, v) in nomeados {
            r.define(&k, v);
        }
        return Ok(vec![Obj::Registro(r)]);
    }
    if let Some((k, _)) = nomeados.first() {
        return Err(err(format!("`{nome}` não aceita o argumento nomeado `{k}`"), n));
    }
    let k = match nome {
        "isfield" | "rmfield" => 2,
        _ => 1,
    };
    if pos.len() != k {
        return Err(err(
            format!("`{nome}` aceita {k} argumento(s), recebeu {}", pos.len()),
            n,
        ));
    }
    let r = match nome {
        "islist" => logico(matches!(pos[0], Obj::Lista(_))),
        "isrecord" => logico(matches!(pos[0], Obj::Registro(_))),
        "fields" => {
            let r = registro(nome, &pos[0], n)?;
            Obj::lista(
                r.campos()
                    .iter()
                    .map(|(c, _)| Obj::Array(Value::text(c)))
                    .collect(),
            )
        }
        "isfield" => {
            // Fora de um registro, nenhum campo existe (falso, sem erro).
            let tem = |c: &str| matches!(&pos[0], Obj::Registro(r) if r.campo(c).is_some());
            match &pos[1] {
                Obj::Lista(l) => {
                    let mut v = Vec::with_capacity(l.numel());
                    for x in l.as_slice() {
                        let Some(c) = texto(x) else {
                            return Err(err("os nomes de `isfield` são textos", n));
                        };
                        v.push(tem(&c));
                    }
                    Obj::Array(Value::Logical(
                        NdArray::from_shape_vec(l.dims(), v).expect("forma"),
                    ))
                }
                o => match texto(o) {
                    Some(c) => logico(tem(&c)),
                    None => return Err(err("o nome de `isfield` é um texto ou uma lista de textos", n)),
                },
            }
        }
        _ => {
            let mut r = registro(nome, &pos[0], n)?.clone();
            let nomes: Vec<String> = match &pos[1] {
                Obj::Lista(l) => l
                    .as_slice()
                    .iter()
                    .map(|x| texto(x).ok_or_else(|| err("os nomes de `rmfield` são textos", n)))
                    .collect::<Result<_, _>>()?,
                o => vec![
                    texto(o)
                        .ok_or_else(|| err("o nome de `rmfield` é um texto ou uma lista de textos", n))?,
                ],
            };
            for c in &nomes {
                if r.remove(c).is_none() {
                    return Err(erro_em(
                        "chimalab:execucao:campoAusente",
                        format!("o registro não tem o campo `{c}`"),
                        n,
                    ));
                }
            }
            Obj::Registro(r)
        }
    };
    Ok(vec![r])
}
