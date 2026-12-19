//! Exibição de valores no console e em f-strings (DT-40).
//!
//! - Números com até 10 algarismos significativos (7 em `single`), sem zeros à direita;
//!   inteiros exatos (< 1e15) sem casa decimal; os demais em notação científica quando o
//!   expoente sai de [−5, algarismos).
//! - Escalares na mesma linha do nome; matrizes abaixo, com o tamanho (e a classe, se não for
//!   `double`) no cabeçalho e colunas alinhadas à direita.

use crate::Value;
use crate::avaliador::Obj;

/// `r×c×…`.
pub fn tamanho(dims: &[usize]) -> String {
    dims.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("×")
}

/// Número com `sig` algarismos significativos, sem zeros à direita.
fn com_algarismos(x: f64, sig: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Inf".into() } else { "-Inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() {
            "-0".into()
        } else {
            "0".into()
        };
    }
    if x.fract() == 0.0 && x.abs() < 1e15 {
        return format!("{x:.0}");
    }
    // Arredonda para `sig` algarismos e decide a notação pelo expoente já arredondado.
    let e = format!("{:.*e}", sig - 1, x);
    let (mant, exp) = e.split_once('e').expect("formato científico");
    let exp: i32 = exp.parse().expect("expoente");
    let (sinal, digitos) = match mant.strip_prefix('-') {
        Some(m) => ("-", m.replace('.', "")),
        None => ("", mant.replace('.', "")),
    };
    let digitos = digitos.trim_end_matches('0');
    let digitos = if digitos.is_empty() { "0" } else { digitos };
    // Fixa só quando a parte inteira cabe nos algarismos exibidos: 12345678901,5 com 10
    // algarismos seria "12345678900", que parece exato e erra as unidades.
    // Um não inteiro nunca aparece sem casa decimal: se o arredondamento comeu as casas
    // (0,9999999999999998 → "1"), mostra todos os algarismos ("1.000000000"); se nem assim
    // sobra casa decimal (1234567890,5), vai para a notação científica.
    let sem_decimais = exp >= 0 && digitos.len() <= exp as usize + 1;
    let digitos_cheios;
    let digitos = if sem_decimais && exp < sig as i32 - 1 {
        digitos_cheios = format!("{digitos}{}", "0".repeat(sig - digitos.len()));
        digitos_cheios.as_str()
    } else {
        digitos
    };
    let sem_decimais = sem_decimais && exp >= sig as i32 - 1;
    if (-5..sig as i32).contains(&exp) && !sem_decimais {
        let s = if exp < 0 {
            format!("0.{}{}", "0".repeat((-exp - 1) as usize), digitos)
        } else {
            let int_len = exp as usize + 1;
            if digitos.len() <= int_len {
                format!("{}{}", digitos, "0".repeat(int_len - digitos.len()))
            } else {
                format!("{}.{}", &digitos[..int_len], &digitos[int_len..])
            }
        };
        format!("{sinal}{s}")
    } else {
        let m = if digitos.len() > 1 {
            format!("{}.{}", &digitos[..1], &digitos[1..])
        } else {
            digitos.to_string()
        };
        format!("{sinal}{m}e{exp}")
    }
}

/// Número `double` como exibido.
pub fn numero(x: f64) -> String {
    com_algarismos(x, 10)
}

fn complexo(re: f64, im: f64, sig: usize) -> String {
    let sinal = if im.is_sign_negative() && !im.is_nan() {
        "-"
    } else {
        "+"
    };
    format!(
        "{} {sinal} {}i",
        com_algarismos(re, sig),
        com_algarismos(im.abs(), sig)
    )
}

/// Acima disto, matrizes aparecem resumidas (as 3 primeiras e as 3 últimas linhas e colunas).
pub const LIMITE_EXIBICAO: usize = 1000;

/// Formatador do elemento k (ordem de coluna), sem formatar os demais.
fn formatador(v: &Value) -> Box<dyn Fn(usize) -> String + '_> {
    match v {
        Value::Double(a) => {
            let x = a.as_slice();
            Box::new(move |k| numero(x[k]))
        }
        Value::Complex(a) => {
            let z = a.as_slice();
            Box::new(move |k| complexo(z[k].re, z[k].im, 10))
        }
        Value::Single(a) => {
            let x = a.as_slice();
            Box::new(move |k| com_algarismos(f64::from(x[k]), 7))
        }
        Value::Int(d) => {
            let x = d.to_i128();
            Box::new(move |k| x[k].to_string())
        }
        Value::Logical(a) => {
            let x = a.as_slice();
            Box::new(move |k| if x[k] { "true" } else { "false" }.to_string())
        }
        Value::Char(a) => {
            let x = a.as_slice();
            Box::new(move |k| x[k].to_string())
        }
    }
}

/// Índices mostrados de uma dimensão de tamanho n (`None` marca o resumo).
fn mostrados(n: usize, resumir: bool) -> Vec<Option<usize>> {
    if resumir && n > 6 {
        vec![
            Some(0),
            Some(1),
            Some(2),
            None,
            Some(n - 3),
            Some(n - 2),
            Some(n - 1),
        ]
    } else {
        (0..n).map(Some).collect()
    }
}

/// Nome da classe, se não for `double`.
fn classe_extra(v: &Value) -> String {
    match v {
        Value::Double(_) | Value::Complex(_) => String::new(),
        outro => format!(" {}", outro.class().name()),
    }
}

/// Linhas de uma fatia 2-D (`r` linhas, `c` colunas a partir de `ini`), alinhadas; resumida se
/// pedido.
fn fatia(
    el: &dyn Fn(usize) -> String,
    r: usize,
    c: usize,
    ini: usize,
    recuo: &str,
    texto: bool,
    resumir: bool,
) -> Vec<String> {
    let linhas = mostrados(r, resumir);
    if texto {
        return linhas
            .iter()
            .map(|i| match i {
                Some(i) => {
                    let s: String = (0..c).map(|j| el(ini + i + j * r)).collect();
                    format!("{recuo}{s:?}")
                }
                None => format!("{recuo}⋮"),
            })
            .collect();
    }
    let colunas = mostrados(c, resumir);
    let celula = |i: Option<usize>, j: Option<usize>| match (i, j) {
        (Some(i), Some(j)) => el(ini + i + j * r),
        (None, Some(_)) => "⋮".to_string(),
        (Some(_), None) => "…".to_string(),
        (None, None) => "⋱".to_string(),
    };
    let tabela: Vec<Vec<String>> = linhas
        .iter()
        .map(|&i| colunas.iter().map(|&j| celula(i, j)).collect())
        .collect();
    let largura = tabela
        .iter()
        .flatten()
        .map(|t| t.chars().count())
        .max()
        .unwrap_or(0);
    tabela
        .iter()
        .map(|l| {
            let campos: Vec<String> = l.iter().map(|t| format!("{t:>largura$}")).collect();
            format!("{recuo}{}", campos.join("  "))
        })
        .collect()
}

/// Corpo da exibição (sem o nome), como em `disp`. Textos saem crus, sem aspas.
pub fn corpo(o: &Obj) -> String {
    match o {
        Obj::Array(Value::Char(a)) => {
            let r = a.dims()[0];
            let c = a.numel().checked_div(r).unwrap_or(0);
            (0..r)
                .map(|i| (0..c).map(|j| a.as_slice()[i + j * r]).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n")
        }
        Obj::Array(v) => corpo_array(v, "").join("\n"),
        Obj::Lista(_) | Obj::Registro(_) | Obj::Dict(_) => corpo_conteiner(o).join("\n"),
        f => descreve_funcao(f),
    }
}

/// Resumo de um valor numa linha (elementos de listas e campos de registros): escalares e
/// textos por extenso; o resto pela forma e classe.
pub fn resumo(o: &Obj) -> String {
    match o {
        Obj::Array(v) => {
            let d = v.dims();
            let texto = matches!(v, Value::Char(_)) && d.len() == 2 && d[0] <= 1;
            if v.numel() == 1 || texto || v.numel() == 0 {
                corpo_array(v, "").join(" ")
            } else {
                let classe = if v.is_complex() {
                    "double complexo".to_string()
                } else {
                    v.class().name().to_string()
                };
                format!("{} {classe}", tamanho(d))
            }
        }
        Obj::Lista(l) => format!("lista {}", tamanho(l.dims())),
        Obj::Registro(r) => {
            let nomes: Vec<&str> = r.campos().iter().map(|(c, _)| c.as_str()).collect();
            format!("registro ({})", nomes.join(", "))
        }
        Obj::Dict(d) => match d.len() {
            0 => "dicionário vazio".into(),
            1 => "dicionário com 1 entrada".into(),
            n => format!("dicionário com {n} entradas"),
        },
        f => descreve_funcao(f),
    }
}

/// Linhas de uma lista (cabeçalho e um elemento por linha) ou de um registro (um campo por
/// linha, na ordem de criação). Listas grandes mostram os 3 primeiros e os 3 últimos.
fn corpo_conteiner(o: &Obj) -> Vec<String> {
    match o {
        Obj::Lista(l) => {
            let d = l.dims();
            let mut out = vec![format!("lista {}", tamanho(d))];
            let n = l.numel();
            let vetor = d.len() == 2 && (d[0] == 1 || d[1] == 1);
            for k in mostrados(n, n > LIMITE_EXIBICAO.min(20)) {
                let Some(k) = k else {
                    out.push("  ⋮".into());
                    continue;
                };
                let rotulo = if vetor {
                    format!("[{}]", k + 1)
                } else {
                    let sub = l.subscripts(k);
                    let s: Vec<String> = sub.iter().map(|i| (i + 1).to_string()).collect();
                    format!("[{}]", s.join(", "))
                };
                out.push(format!("  {rotulo} {}", resumo(&l.as_slice()[k])));
            }
            out
        }
        Obj::Registro(r) => {
            let mut out = vec![if r.campos().is_empty() {
                "registro sem campos".to_string()
            } else {
                "registro".to_string()
            }];
            for (c, v) in r.campos() {
                out.push(format!("  {c}: {}", resumo(v)));
            }
            out
        }
        Obj::Dict(d) => {
            let mut out = vec![resumo(o)];
            let entradas: Vec<_> = d.iter().collect();
            let n = entradas.len();
            for k in mostrados(n, n > LIMITE_EXIBICAO.min(20)) {
                match k {
                    Some(k) => {
                        let (c, v) = entradas[k];
                        out.push(format!("  {} => {}", resumo(c), resumo(v)));
                    }
                    None => out.push("  ⋮".into()),
                }
            }
            out
        }
        _ => unreachable!("só contêineres"),
    }
}

fn descreve_funcao(o: &Obj) -> String {
    match o {
        Obj::Anonima(a) => format!("função anônima ({})", a.params.join(", ")),
        Obj::Funcao(f) => {
            let ps: Vec<String> = f
                .params
                .iter()
                .map(|p| match &p.default {
                    Some(_) => format!("{}=…", p.name),
                    None => p.name.clone(),
                })
                .collect();
            format!("função {}({})", f.nome, ps.join(", "))
        }
        Obj::Embutida(n) => format!("função embutida {n}"),
        Obj::Array(_) | Obj::Lista(_) | Obj::Registro(_) | Obj::Dict(_) => unreachable!("só funções"),
    }
}

/// Linhas do corpo de um array; a primeira pode ir na linha do nome.
fn corpo_array(v: &Value, recuo: &str) -> Vec<String> {
    let dims = v.dims();
    let texto = matches!(v, Value::Char(_));
    // O texto vazio (0×0 ou 1×0) aparece como texto; outros vazios de caractere mostram a forma.
    if texto && dims.len() == 2 && dims[0] <= 1 && dims[1] == 0 {
        return vec!["\"\"".into()];
    }
    if v.numel() == 0 {
        return vec![format!("[] ({}{})", tamanho(dims), classe_extra(v))];
    }
    let el = formatador(v);
    if texto && dims.len() == 2 && dims[0] == 1 {
        let s: String = (0..v.numel()).map(&el).collect();
        return vec![format!("{s:?}")];
    }
    if v.numel() == 1 {
        return vec![el(0)];
    }
    let resumir = v.numel() > LIMITE_EXIBICAO;
    let mut out = vec![format!("{}{}", tamanho(dims), classe_extra(v))];
    let (r, c) = (dims[0], dims[1]);
    let fatias: usize = dims[2..].iter().product();
    let dentro = format!("{recuo}  ");
    if dims.len() == 2 {
        out.extend(fatia(&*el, r, c, 0, &dentro, texto, resumir));
        return out;
    }
    for k in mostrados(fatias, resumir) {
        let Some(k) = k else {
            out.push(format!("{dentro}…"));
            continue;
        };
        // Índices das dimensões ≥ 3 desta fatia (base 1).
        let mut resto = k;
        let mut sub = Vec::new();
        for &d in &dims[2..] {
            sub.push((resto % d + 1).to_string());
            resto /= d;
        }
        out.push(format!("{dentro}[:, :, {}]", sub.join(", ")));
        out.extend(fatia(
            &*el,
            r,
            c,
            k * r * c,
            &format!("{dentro}  "),
            texto,
            resumir,
        ));
    }
    out
}

/// `nome = valor`, como no console.
pub fn com_nome(nome: &str, o: &Obj) -> String {
    let linhas = match o {
        Obj::Array(v) => corpo_array(v, ""),
        Obj::Lista(_) | Obj::Registro(_) | Obj::Dict(_) => corpo_conteiner(o),
        f => vec![descreve_funcao(f)],
    };
    let mut t = format!("{nome} = {}", linhas[0]);
    for l in &linhas[1..] {
        t.push('\n');
        t.push_str(l);
    }
    t
}

/// Especificação de formato de f-string: `[<>^][+][0][largura][.precisão][f|e|g|d|s]`.
struct Spec {
    alinha: Option<char>,
    /// `+`: sinal também nos não negativos.
    sinal: bool,
    /// `0`: completa cada número com zeros depois do sinal até a largura.
    zeros: bool,
    largura: usize,
    precisao: Option<usize>,
    tipo: Option<char>,
}

fn le_spec(s: &str) -> Result<Spec, String> {
    let invalido = || format!("formato `{s}` inválido (use, por exemplo, `.3f`, `10.2e`, `d` ou `>8`)");
    let mut c = s.chars().peekable();
    let alinha = match c.peek() {
        Some(&a @ ('<' | '>' | '^')) => {
            c.next();
            Some(a)
        }
        _ => None,
    };
    let sinal = c.next_if_eq(&'+').is_some();
    let zeros = c.next_if_eq(&'0').is_some();
    let mut largura = String::new();
    while let Some(&d) = c.peek().filter(|d| d.is_ascii_digit()) {
        largura.push(d);
        c.next();
    }
    let mut precisao = None;
    if c.peek() == Some(&'.') {
        c.next();
        let mut p = String::new();
        while let Some(&d) = c.peek().filter(|d| d.is_ascii_digit()) {
            p.push(d);
            c.next();
        }
        precisao = Some(p.parse::<usize>().map_err(|_| invalido())?);
    }
    let tipo = c.next();
    if c.next().is_some() || tipo.is_some_and(|t| !"fegds".contains(t)) {
        return Err(invalido());
    }
    if precisao.is_some_and(|p| p > 30) || largura.len() > 3 {
        return Err(invalido());
    }
    if zeros && (largura.is_empty() || alinha.is_some()) {
        return Err(format!(
            "formato `{s}`: o `0` completa com zeros até a largura (ex.: `05d`) e não combina com alinhamento"
        ));
    }
    Ok(Spec {
        alinha,
        sinal,
        zeros,
        largura: largura.parse().unwrap_or(0),
        precisao,
        tipo,
    })
}

fn formata_num(x: f64, sp: &Spec) -> Result<String, String> {
    let s = formata_num_sem_sinal(x, sp)?;
    let s = if sp.sinal && !s.starts_with('-') && !x.is_nan() {
        format!("+{s}")
    } else {
        s
    };
    Ok(match (sp.zeros, x.is_finite()) {
        (true, true) => com_zeros(&s, sp.largura),
        // Inf e NaN não ganham zeros: só a largura, com espaços.
        (true, false) => format!("{s:>w$}", w = sp.largura),
        _ => s,
    })
}

/// Zeros entre o sinal e os algarismos até `largura` caracteres.
fn com_zeros(s: &str, largura: usize) -> String {
    let n = s.chars().count();
    if n >= largura {
        return s.to_string();
    }
    let (sinal, resto) = match s.chars().next() {
        Some(c @ ('-' | '+')) => (c.to_string(), &s[1..]),
        _ => (String::new(), s),
    };
    format!("{sinal}{}{resto}", "0".repeat(largura - n))
}

fn formata_num_sem_sinal(x: f64, sp: &Spec) -> Result<String, String> {
    if !x.is_finite() {
        return Ok(numero(x));
    }
    Ok(match (sp.tipo, sp.precisao) {
        (Some('f'), p) => format!("{:.*}", p.unwrap_or(6), x),
        (Some('e'), p) => {
            let s = format!("{:.*e}", p.unwrap_or(6), x);
            // Expoente com sinal e dois algarismos: 1.5e+03.
            let (m, e) = s.split_once('e').expect("científico");
            let e: i32 = e.parse().expect("expoente");
            format!("{m}e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs())
        }
        (Some('g'), p) => com_algarismos(x, p.unwrap_or(6).max(1)),
        (Some('d'), Some(_)) => return Err("o formato `d` não tem precisão".into()),
        (Some('d'), None) => {
            if x.fract() != 0.0 {
                return Err(format!("o formato `d` exige inteiro, veio {}", numero(x)));
            }
            format!("{x:.0}")
        }
        (Some('s'), _) => return Err("o formato `s` é só para textos".into()),
        (_, Some(p)) => com_algarismos(x, p.max(1)),
        (_, None) => numero(x),
    })
}

fn alinha(s: String, sp: &Spec, padrao: char) -> String {
    let n = s.chars().count();
    if n >= sp.largura {
        return s;
    }
    let falta = sp.largura - n;
    match sp.alinha.unwrap_or(padrao) {
        '<' => format!("{s}{}", " ".repeat(falta)),
        '^' => format!("{}{s}{}", " ".repeat(falta / 2), " ".repeat(falta - falta / 2)),
        _ => format!("{}{s}", " ".repeat(falta)),
    }
}

/// Texto de um valor dentro de uma f-string, com o formato opcional.
pub fn em_fstring(o: &Obj, formato: Option<&str>) -> Result<String, String> {
    let v = match o {
        Obj::Array(v) => v,
        Obj::Lista(_) | Obj::Registro(_) | Obj::Dict(_) => return Ok(resumo(o)),
        f => return Ok(descreve_funcao(f)),
    };
    let sp = le_spec(formato.unwrap_or(""))?;
    if (sp.zeros || sp.sinal) && matches!(v, Value::Char(_) | Value::Logical(_) | Value::Complex(_)) {
        return Err("`+` e `0` valem só para números reais".into());
    }
    if let Value::Char(a) = v {
        if sp.tipo.is_some_and(|t| t != 's') || sp.precisao.is_some() {
            return Err("textos só aceitam largura e alinhamento (`>10`, `<10`, `^10`, `s`)".into());
        }
        let r = a.dims()[0].max(1);
        let c = a.numel() / r;
        let linhas: Vec<String> = (0..r)
            .map(|i| (0..c).map(|j| a.as_slice()[i + j * r]).collect())
            .collect();
        return Ok(alinha(linhas.join("\n"), &sp, '<'));
    }
    let um = |k: usize| -> Result<String, String> {
        match v {
            Value::Double(a) => formata_num(a.as_slice()[k], &sp),
            Value::Single(a) => formata_num(f64::from(a.as_slice()[k]), &sp),
            Value::Int(d) => {
                let x = d.to_i128()[k];
                match sp.tipo {
                    None | Some('d') if sp.precisao.is_none() => {
                        let t = if sp.sinal && x >= 0 {
                            format!("+{x}")
                        } else {
                            x.to_string()
                        };
                        Ok(if sp.zeros { com_zeros(&t, sp.largura) } else { t })
                    }
                    _ => formata_num(x as f64, &sp),
                }
            }
            Value::Logical(a) => {
                if sp.tipo.is_some() || sp.precisao.is_some() {
                    return Err("valores lógicos só aceitam largura e alinhamento".into());
                }
                Ok(if a.as_slice()[k] { "true" } else { "false" }.into())
            }
            Value::Complex(a) => {
                let z = a.as_slice()[k];
                let im = formata_num(z.im.abs(), &sp)?;
                let sinal = if z.im.is_sign_negative() && !z.im.is_nan() {
                    '-'
                } else {
                    '+'
                };
                Ok(format!("{} {sinal} {im}i", formata_num(z.re, &sp)?))
            }
            Value::Char(_) => unreachable!("tratado acima"),
        }
    };
    let s = if v.numel() == 1 {
        um(0)?
    } else {
        // Vetores e matrizes: linhas separadas por `;`, como no literal.
        let dims = v.dims();
        let r = dims[0];
        let c = v.numel().checked_div(r).unwrap_or(0);
        let mut linhas = Vec::with_capacity(r);
        for i in 0..r {
            let campos = (0..c).map(|j| um(i + j * r)).collect::<Result<Vec<_>, _>>()?;
            linhas.push(campos.join(" "));
        }
        format!("[{}]", linhas.join("; "))
    };
    // Com `0`, a largura já valeu para cada número.
    Ok(if sp.zeros { s } else { alinha(s, &sp, '>') })
}
