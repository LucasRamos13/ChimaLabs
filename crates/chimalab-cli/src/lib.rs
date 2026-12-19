//! Console e execução de scripts do ChimaLab (F001).
//!
//! O console lê linha a linha e executa quando a entrada está completa: delimitadores e
//! comentários fechados e, se abriu um bloco, depois da linha em branco que o encerra (DT-39,
//! resposta 46.A). O workspace persiste entre as entradas.

use std::io::{self, BufRead, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use chimalab_lang::lexico::incomplete;
use chimalab_runtime::{ErroExec, Interpretador, Resultado};

/// Prompt de entrada nova.
pub const PROMPT: &str = ">> ";
/// Prompt de continuação (bloco ou delimitador aberto).
pub const CONTINUA: &str = ".. ";

/// Estado compartilhado com o tratador de Ctrl+C (resposta 52.A).
#[derive(Clone, Debug, Default)]
pub struct Controle {
    /// Pedido de interrupção, lido pelo interpretador.
    sinal: Arc<AtomicBool>,
    /// Há código em execução.
    executando: Arc<AtomicBool>,
    /// Ctrl+C no prompt: descartar o bloco que estava sendo digitado.
    descartar: Arc<AtomicBool>,
}

/// O que fazer com um Ctrl+C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reacao {
    /// Pede ao código em execução que pare (na próxima volta de laço ou chamada); o workspace
    /// fica como estava.
    Interrompe,
    /// Segundo Ctrl+C antes de o primeiro ser atendido (uma conta longa dentro de uma função
    /// embutida): encerra o processo.
    Encerra,
    /// Nada em execução: descarta o bloco pendente e volta ao prompt.
    Descarta,
}

impl Controle {
    /// Controle novo, sem pedidos.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reação a um Ctrl+C (chamada pelo tratador, em outra thread).
    pub fn ctrl_c(&self) -> Reacao {
        if self.executando.load(Ordering::SeqCst) {
            if self.sinal.swap(true, Ordering::SeqCst) {
                Reacao::Encerra
            } else {
                Reacao::Interrompe
            }
        } else {
            self.descartar.store(true, Ordering::SeqCst);
            Reacao::Descarta
        }
    }

    /// `true` enquanto há código em execução.
    pub fn executando(&self) -> bool {
        self.executando.load(Ordering::SeqCst)
    }

    /// Interpretador ligado a este controle.
    fn interpretador(&self) -> Interpretador {
        let mut it = Interpretador::new();
        it.usa_sinal_de_interrupcao(self.sinal.clone());
        it
    }

    /// Executa `f` marcada como em execução. O sinal é desligado antes de marcar: um Ctrl+C
    /// depois da marca sempre vale para esta execução (o interpretador não o zera ao começar).
    fn roda(&self, f: impl FnOnce() -> Resultado) -> Resultado {
        self.sinal.store(false, Ordering::SeqCst);
        self.executando.store(true, Ordering::SeqCst);
        let r = f();
        self.executando.store(false, Ordering::SeqCst);
        r
    }
}

/// Sessão de console: lê de `entrada` até o fim e escreve o que cada entrada exibe em `saida`.
/// Com `prompts`, escreve `>> ` e `.. ` antes de cada linha (modo interativo). Um Ctrl+C
/// ([`Controle::ctrl_c`]) interrompe a execução ou, no prompt, descarta o bloco pendente.
pub fn sessao<R: BufRead, W: Write>(
    entrada: R,
    saida: &mut W,
    prompts: bool,
    controle: &Controle,
) -> io::Result<()> {
    let mut it = controle.interpretador();
    let mut pendente = String::new();
    let mut linhas = entrada.lines();
    loop {
        if prompts {
            write!(saida, "{}", if pendente.is_empty() { PROMPT } else { CONTINUA })?;
            saida.flush()?;
        }
        let Some(linha) = linhas.next() else {
            // Fim da entrada: executa o que sobrou (um bloco sem a linha em branco final).
            if !pendente.trim().is_empty() && !controle.descartar.swap(false, Ordering::SeqCst) {
                executa(&mut it, &pendente, saida, controle)?;
            }
            return Ok(());
        };
        let linha = linha?;
        if controle.descartar.swap(false, Ordering::SeqCst) {
            pendente.clear();
        }
        if pendente.is_empty() && linha.trim().is_empty() {
            continue;
        }
        pendente.push_str(&linha);
        pendente.push('\n');
        if !incomplete(&pendente) {
            executa(&mut it, &pendente, saida, controle)?;
            pendente.clear();
        }
    }
}

fn executa<W: Write>(
    it: &mut Interpretador,
    src: &str,
    saida: &mut W,
    controle: &Controle,
) -> io::Result<()> {
    let t = texto_com_erro(src, controle.roda(|| it.executa(src)));
    if !t.is_empty() {
        writeln!(saida, "{t}")?;
    }
    Ok(())
}

/// Erro com a linha do código e um `^` na coluna (tabulações preservadas no recuo).
pub fn formata_erro(src: &str, e: &ErroExec) -> String {
    let mut t = format!("erro: {e}");
    if let Some(linha) = src.lines().nth(e.linha.saturating_sub(1)) {
        let recuo: String = linha
            .chars()
            .take(e.coluna.saturating_sub(1))
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        t.push_str(&format!("\n  {linha}\n  {recuo}^"));
    }
    t
}

fn texto_com_erro(src: &str, r: Resultado) -> String {
    let mut t: Vec<String> = r.saidas.iter().map(|s| s.to_string()).collect();
    if let Some(e) = &r.erro {
        t.push(formata_erro(src, e));
    }
    t.join("\n")
}

/// Executa um programa inteiro (script ou `-c`). Devolve o texto exibido e, se houver, o erro
/// (para a saída de erro e o código de saída 1).
pub fn executa_programa(src: &str, controle: &Controle) -> (String, Option<String>) {
    executa_como(src, false, controle)
}

/// Como [`executa_programa`], mas como documento: só a última instrução do nível de cima é
/// exibida (DT-34); `disp` e avisos continuam.
pub fn executa_documento(src: &str, controle: &Controle) -> (String, Option<String>) {
    executa_como(src, true, controle)
}

fn executa_como(src: &str, documento: bool, controle: &Controle) -> (String, Option<String>) {
    let mut it = controle.interpretador();
    let r = controle.roda(|| {
        if documento {
            it.executa_documento(src)
        } else {
            it.executa(src)
        }
    });
    let saidas: Vec<String> = r.saidas.iter().map(|s| s.to_string()).collect();
    (saidas.join("\n"), r.erro.map(|e| formata_erro(src, &e)))
}
