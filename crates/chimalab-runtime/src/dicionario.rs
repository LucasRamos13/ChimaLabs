//! Dicionários (DT-41 item 5, F025): chave → valor com a ordem de inserção preservada e
//! inserção, busca e remoção O(1) amortizado.
//!
//! Tabela de dispersão (`HashMap` da biblioteca padrão) da chave para a posição num vetor de
//! entradas na ordem de inserção. A remoção deixa uma lápide no vetor, compactado quando as
//! lápides passam da metade. Chaves: texto, número real ou lógico; o tipo fica fixo na primeira
//! chave (regra do F025). Números se comparam pelo valor, sem a classe (`int8(3)` e `3` são a
//! mesma chave, `-0` e `0` também); inteiros grandes ficam exatos; NaN não é chave.

use std::collections::HashMap;

use crate::avaliador::Obj;
use crate::value::Value;

/// Chave normalizada.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Chave {
    Texto(String),
    /// Número de valor inteiro (de qualquer classe).
    Inteiro(i128),
    /// Número real não inteiro (bits do `f64`).
    Real(u64),
    Logico(bool),
}

/// Tipo das chaves de um dicionário.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TipoChave {
    Texto,
    Numero,
    Logico,
}

impl TipoChave {
    pub(crate) fn nome(self) -> &'static str {
        match self {
            TipoChave::Texto => "texto",
            TipoChave::Numero => "número",
            TipoChave::Logico => "lógico",
        }
    }
}

impl Chave {
    /// A chave de `o`, ou a explicação de por que não serve.
    pub(crate) fn de(o: &Obj) -> Result<Chave, String> {
        let Obj::Array(v) = o else {
            return Err(format!(
                "a chave precisa ser texto, número ou lógico; veio {}",
                o.tipo()
            ));
        };
        if let Value::Char(t) = v {
            if t.dims().len() == 2 && t.dims()[0] <= 1 || t.numel() == 0 {
                return Ok(Chave::Texto(t.as_slice().iter().collect()));
            }
            return Err("a chave de texto precisa ser de uma linha".into());
        }
        if v.numel() != 1 {
            return Err(format!(
                "a chave precisa ser um escalar (ou um texto); veio {}",
                dims_txt(v.dims())
            ));
        }
        match v {
            Value::Logical(a) => Ok(Chave::Logico(a.as_slice()[0])),
            Value::Int(i) => Ok(Chave::Inteiro(i.to_i128()[0])),
            Value::Double(a) => numero(a.as_slice()[0]),
            Value::Single(a) => numero(f64::from(a.as_slice()[0])),
            Value::Complex(_) => Err("um complexo não é chave".into()),
            Value::Char(_) => unreachable!("tratado acima"),
        }
    }

    pub(crate) fn tipo(&self) -> TipoChave {
        match self {
            Chave::Texto(_) => TipoChave::Texto,
            Chave::Inteiro(_) | Chave::Real(_) => TipoChave::Numero,
            Chave::Logico(_) => TipoChave::Logico,
        }
    }
}

fn dims_txt(d: &[usize]) -> String {
    d.iter().map(ToString::to_string).collect::<Vec<_>>().join("×")
}

fn numero(x: f64) -> Result<Chave, String> {
    if x.is_nan() {
        return Err("NaN não é chave (NaN é diferente de si mesmo)".into());
    }
    // 2^127: acima disso o valor não cabe em i128 (e já não tem parte fracionária).
    if x.fract() == 0.0 && x.abs() < 1.7014118346046923e38 {
        // `as` é exato aqui: valor inteiro dentro do alcance; -0 vira 0.
        #[allow(clippy::cast_possible_truncation)]
        return Ok(Chave::Inteiro(x as i128));
    }
    Ok(Chave::Real(x.to_bits()))
}

/// Dicionário com a ordem de inserção.
#[derive(Clone, Debug, Default)]
pub struct Dicionario {
    tipo: Option<TipoChave>,
    posicao: HashMap<Chave, usize>,
    /// (chave normalizada, chave como foi escrita na primeira inserção, valor); `None` é lápide.
    entradas: Vec<Option<(Chave, Obj, Obj)>>,
}

impl PartialEq for Dicionario {
    /// Mesmas entradas na mesma ordem (a igualdade da linguagem, em `isequal`, ignora a ordem).
    fn eq(&self, outro: &Self) -> bool {
        self.len() == outro.len()
            && self
                .iter()
                .zip(outro.iter())
                .all(|((k1, v1), (k2, v2))| Chave::de(k1).ok() == Chave::de(k2).ok() && v1 == v2)
    }
}

impl Dicionario {
    /// Dicionário vazio, sem tipo de chave.
    pub fn new() -> Self {
        Self::default()
    }

    /// Número de entradas.
    pub fn len(&self) -> usize {
        self.posicao.len()
    }

    /// `true` sem entradas.
    pub fn is_empty(&self) -> bool {
        self.posicao.is_empty()
    }

    /// Entradas (chave, valor) na ordem de inserção.
    pub fn iter(&self) -> impl Iterator<Item = (&Obj, &Obj)> {
        self.entradas.iter().flatten().map(|(_, k, v)| (k, v))
    }

    /// Confere o tipo da chave contra o do dicionário.
    pub(crate) fn confere(&self, k: &Chave) -> Result<(), String> {
        match self.tipo {
            Some(t) if t != k.tipo() => Err(format!(
                "este dicionário tem chaves de {}; veio uma chave de {}",
                t.nome(),
                k.tipo().nome()
            )),
            _ => Ok(()),
        }
    }

    pub(crate) fn get(&self, k: &Chave) -> Option<&Obj> {
        let &i = self.posicao.get(k)?;
        self.entradas[i].as_ref().map(|(_, _, v)| v)
    }

    pub(crate) fn contem(&self, k: &Chave) -> bool {
        self.posicao.contains_key(k)
    }

    /// Insere ou troca (a posição e a grafia da chave ficam as da primeira inserção). O tipo
    /// já deve ter sido conferido.
    pub(crate) fn insere(&mut self, k: Chave, original: Obj, v: Obj) {
        self.tipo.get_or_insert(k.tipo());
        if let Some(&i) = self.posicao.get(&k) {
            if let Some((_, _, x)) = &mut self.entradas[i] {
                *x = v;
            }
            return;
        }
        self.posicao.insert(k.clone(), self.entradas.len());
        self.entradas.push(Some((k, original, v)));
    }

    /// Remove a entrada, se existir.
    pub(crate) fn remove(&mut self, k: &Chave) -> Option<Obj> {
        let i = self.posicao.remove(k)?;
        let (_, _, v) = self.entradas[i].take()?;
        if self.entradas.len() > 8 && self.posicao.len() * 2 < self.entradas.len() {
            self.compacta();
        }
        Some(v)
    }

    fn compacta(&mut self) {
        self.entradas.retain(Option::is_some);
        for (i, e) in self.entradas.iter().enumerate() {
            let (k, _, _) = e.as_ref().expect("sem lápides");
            *self.posicao.get_mut(k).expect("chave presente") = i;
        }
    }

    /// Chaves de texto (para sugerir a mais próxima).
    pub(crate) fn textos(&self) -> impl Iterator<Item = &str> {
        self.entradas.iter().flatten().filter_map(|(k, _, _)| match k {
            Chave::Texto(s) => Some(s.as_str()),
            _ => None,
        })
    }

    /// Tamanho do vetor de entradas, lápides incluídas.
    #[cfg(test)]
    fn capacidade_usada(&self) -> usize {
        self.entradas.len()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn n(x: f64) -> Obj {
        Obj::Array(Value::scalar(x))
    }

    #[test]
    fn remocao_compacta_e_mantem_a_ordem() {
        let mut d = Dicionario::new();
        for i in 0..100 {
            let k = Chave::de(&n(f64::from(i))).unwrap();
            d.insere(k, n(f64::from(i)), n(f64::from(i * 10)));
        }
        for i in (0..100).filter(|i| i % 3 != 0) {
            assert!(d.remove(&Chave::de(&n(f64::from(i))).unwrap()).is_some());
        }
        assert_eq!(d.len(), 34);
        assert!(d.capacidade_usada() < 100, "compactou");
        let ks: Vec<f64> = d
            .iter()
            .map(|(k, _)| match k {
                Obj::Array(v) => v.to_f64s().unwrap()[0],
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(
            ks,
            (0..100).filter(|i| i % 3 == 0).map(f64::from).collect::<Vec<_>>()
        );
        for i in (0..100).filter(|i| i % 3 == 0) {
            assert_eq!(
                d.get(&Chave::de(&n(f64::from(i))).unwrap()),
                Some(&n(f64::from(i * 10)))
            );
        }
        assert!(d.remove(&Chave::de(&n(1.0)).unwrap()).is_none());
    }

    #[test]
    fn chaves_numericas_por_valor() {
        let k = |o: Obj| Chave::de(&o).unwrap();
        assert_eq!(k(n(-0.0)), k(n(0.0)));
        assert_eq!(k(n(3.0)), Chave::Inteiro(3));
        assert_eq!(k(n(0.5)), Chave::Real(0.5f64.to_bits()));
        assert_eq!(k(n(f64::INFINITY)), Chave::Real(f64::INFINITY.to_bits()));
        assert_eq!(k(n(1e300)), Chave::Real(1e300f64.to_bits()));
        assert_eq!(k(n(-1.7e38)), Chave::Inteiro(-1.7e38 as i128));
        assert!(Chave::de(&n(f64::NAN)).is_err());
    }
}
