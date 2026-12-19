//! Funções de listas e registros (DT-41, F009): `record`, `fields`, `isfield`, `rmfield`,
//! `islist` e `isrecord`; de dicionários (F025): `dict`, `keys`, `values`, `get`, `haskey`,
//! `rmkey` e `isdict`. A forma (`numel`, `size`…), `class`, `isequal` e `whos` dos contêineres
//! ficam em `embutidas.rs`, junto com os dos arrays.

use chimalab_array::NdArray;
use chimalab_lang::sintaxe::Node;

use crate::Value;
use crate::avaliador::{ErroExec, Obj, Registro, erro_em, valor_de};
use crate::dicionario::{Chave, Dicionario};

/// Nomes atendidos por este módulo.
pub const NOMES: &[&str] = &[
    "record", "fields", "isfield", "rmfield", "islist", "isrecord", "dict", "keys", "values", "get",
    "haskey", "rmkey", "isdict",
];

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
    if nome == "dict" {
        return cria_dict(pos, nomeados, n).map(|d| vec![Obj::Dict(d)]);
    }
    if let Some((k, _)) = nomeados.first() {
        return Err(err(format!("`{nome}` não aceita o argumento nomeado `{k}`"), n));
    }
    let (min, max) = match nome {
        "isfield" | "rmfield" | "haskey" | "rmkey" => (2, 2),
        "get" => (2, 3),
        _ => (1, 1),
    };
    if pos.len() < min || pos.len() > max {
        let k = if min == max {
            min.to_string()
        } else {
            format!("de {min} a {max}")
        };
        return Err(err(
            format!("`{nome}` aceita {k} argumento(s), recebeu {}", pos.len()),
            n,
        ));
    }
    if matches!(nome, "keys" | "values" | "get" | "haskey" | "rmkey" | "isdict") {
        return funcao_de_dict(nome, pos, n).map(|o| vec![o]);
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

fn chave(o: &Obj, n: &Node) -> Result<Chave, ErroExec> {
    Chave::de(o).map_err(|m| erro_em("chimalab:execucao:chaveInvalida", m, n))
}

/// Insere conferindo o tipo da chave.
fn insere(d: &mut Dicionario, k: Obj, v: Obj, n: &Node) -> Result<(), ErroExec> {
    let c = chave(&k, n)?;
    d.confere(&c)
        .map_err(|m| erro_em("chimalab:execucao:tipoDeChave", m, n))?;
    d.insere(c, k, v);
    Ok(())
}

/// Itens de uma lista, ou os elementos de um array (cada um como escalar).
fn itens(o: &Obj, papel: &str, n: &Node) -> Result<Vec<Obj>, ErroExec> {
    match o {
        Obj::Lista(l) => Ok(l.as_slice().to_vec()),
        Obj::Array(Value::Char(_)) => Err(err(
            format!("as {papel} de `dict` vêm numa lista ({{\"a\", \"b\"}}), não num texto"),
            n,
        )),
        Obj::Array(v) => (1..=v.numel())
            .map(|k| {
                crate::index::subsref(v, &[crate::index::Index::Scalar(k)])
                    .map(Obj::Array)
                    .map_err(|e| err(e.to_string(), n))
            })
            .collect(),
        o => Err(err(
            format!(
                "as {papel} de `dict` vêm numa lista ou num array; veio {}",
                o.tipo()
            ),
            n,
        )),
    }
}

/// `dict()`, `dict(a=1, b=2)` (chaves de texto) e `dict(chaves, valores)`.
fn cria_dict(pos: Vec<Obj>, nomeados: Vec<(String, Obj)>, n: &Node) -> Result<Dicionario, ErroExec> {
    let mut d = Dicionario::new();
    match (pos.len(), nomeados.is_empty()) {
        (0, _) => {
            for (k, v) in nomeados {
                insere(&mut d, Obj::Array(Value::text(&k)), v, n)?;
            }
        }
        (2, true) => {
            let ks = itens(&pos[0], "chaves", n)?;
            let vs = itens(&pos[1], "valores", n)?;
            if ks.len() != vs.len() {
                return Err(err(
                    format!("`dict` recebeu {} chaves e {} valores", ks.len(), vs.len()),
                    n,
                ));
            }
            for (k, v) in ks.into_iter().zip(vs) {
                insere(&mut d, k, v, n)?;
            }
        }
        _ => {
            return Err(err(
                "use dict(), dict(nome=valor, …) ou dict(chaves, valores), sem misturar",
                n,
            ));
        }
    }
    Ok(d)
}

fn dicionario<'a>(nome: &str, o: &'a Obj, n: &Node) -> Result<&'a Dicionario, ErroExec> {
    match o {
        Obj::Dict(d) => Ok(d),
        o => Err(err(
            format!("`{nome}` recebe um dicionário, veio {}", o.tipo()),
            n,
        )),
    }
}

fn funcao_de_dict(nome: &str, mut pos: Vec<Obj>, n: &Node) -> Result<Obj, ErroExec> {
    if nome == "isdict" {
        return Ok(logico(matches!(pos[0], Obj::Dict(_))));
    }
    let d = dicionario(nome, &pos[0], n)?;
    Ok(match nome {
        "keys" => Obj::lista(d.iter().map(|(k, _)| k.clone()).collect()),
        "values" => Obj::lista(d.iter().map(|(_, v)| v.clone()).collect()),
        "haskey" => {
            let k = chave(&pos[1], n)?;
            d.confere(&k)
                .map_err(|m| erro_em("chimalab:execucao:tipoDeChave", m, n))?;
            logico(d.contem(&k))
        }
        "get" => {
            let k = chave(&pos[1], n)?;
            d.confere(&k)
                .map_err(|m| erro_em("chimalab:execucao:tipoDeChave", m, n))?;
            match d.get(&k) {
                Some(v) => v.clone(),
                None if pos.len() == 3 => pos.pop().expect("padrão"),
                None => Obj::Array(Value::doubles(&[0, 0], Vec::new())),
            }
        }
        _ => {
            let mut d = d.clone();
            let ks = match &pos[1] {
                Obj::Lista(l) => l.as_slice().to_vec(),
                o => vec![o.clone()],
            };
            for k in &ks {
                let c = chave(k, n)?;
                if d.remove(&c).is_none() {
                    valor_de(&d, &c, n)?;
                }
            }
            Obj::Dict(d)
        }
    })
}
