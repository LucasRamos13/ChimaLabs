//! Laço do console (F001): entrada linha a linha, blocos fechados por linha em branco,
//! workspace persistente, prompts e o executável.

use std::io::{BufReader, Cursor, Read};
use std::process::Command;

use chimalab_cli::{CONTINUA, Controle, PROMPT, Reacao, executa_programa, sessao};

fn console(entrada: &str, prompts: bool) -> String {
    let mut saida = Vec::new();
    sessao(Cursor::new(entrada), &mut saida, prompts, &Controle::new()).unwrap();
    String::from_utf8(saida).unwrap()
}

/// CA: '1+1' exibe 2 e define ans; ';' suprime; o workspace persiste entre entradas.
#[test]
fn ca1_ca2_expressao_ans_e_ponto_e_virgula() {
    assert_eq!(console("1+1\nans * 10\n", false), "ans = 2\nans = 20\n");
    assert_eq!(console("x = 5;\nx + 1\n", false), "ans = 6\n");
    assert_eq!(console("x = 5;\n\n\ny = x\n", false), "y = 5\n");
}

/// CA: um bloco multilinha só executa depois da linha em branco que o fecha (46.A); um
/// delimitador aberto continua na linha seguinte.
#[test]
fn ca3_bloco_so_executa_no_fim() {
    let entrada = "s = 0;\nfor k in 1:3:\n    s += k;\n    s\n\ns\n";
    // Dentro do laço, `s` sem `;` exibe a cada volta; depois, `s` final.
    assert_eq!(console(entrada, false), "s = 1\ns = 3\ns = 6\ns = 6\n");
    // Prompts: `..` enquanto o bloco está aberto.
    let t = console("if 1:\n    x = 1\n\nx\n", true);
    assert_eq!(
        t,
        format!("{PROMPT}{CONTINUA}{CONTINUA}x = 1\n{PROMPT}x = 1\n{PROMPT}")
    );
    // Delimitador aberto atravessa linhas e executa ao fechar, sem precisar de linha em branco.
    assert_eq!(
        console("A = [1 2\n     3 4]\n", false),
        "A = 2×2\n  1  2\n  3  4\n"
    );
    assert_eq!(
        console("f(1,\n", false),
        "erro: linha 1, coluna 2: abertura sem fechamento\n  f(1,\n   ^\n"
    );
    // Fim da entrada com bloco aberto: executa o que há.
    assert_eq!(console("if 1:\n    z = 2", false), "z = 2\n");
    // Linhas em branco soltas não executam nada.
    assert_eq!(
        console("\n\n   \n", true),
        format!("{PROMPT}{PROMPT}{PROMPT}{PROMPT}")
    );
}

/// CA: erro de sintaxe com posição; o erro não derruba a sessão nem apaga o workspace.
#[test]
fn ca5_erros_nao_encerram_a_sessao() {
    let t = console("a = 1;\nb = (2 +\n)\nc = a + 1\n", false);
    assert_eq!(
        t,
        "erro: linha 2, coluna 1: esperava uma expressão, veio `)`\n  )\n  ^\nc = 2\n"
    );
}

fn executa_programa_(src: &str) -> (String, Option<String>) {
    executa_programa(src, &Controle::new())
}

#[test]
fn scripts_e_executavel() {
    let (t, e) = executa_programa_("def f(x):\n    return 2 * x\ny = f(21)\n");
    assert_eq!((t.as_str(), e), ("y = 42", None));
    let (t, e) = executa_programa_("x = 1\ny = nada\n");
    assert_eq!(t, "x = 1");
    assert_eq!(
        e.unwrap(),
        "erro: linha 2, coluna 5: `nada` não está definido\n  y = nada\n      ^"
    );
    // O executável de verdade: -c, arquivo, versão, uso e código de saída.
    let exe = env!("CARGO_BIN_EXE_chimalab");
    let o = Command::new(exe).args(["-c", "x = 6 * 7"]).output().unwrap();
    assert!(o.status.success());
    assert_eq!(String::from_utf8_lossy(&o.stdout), "x = 42\n");
    let o = Command::new(exe).args(["-c", "y = z"]).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("`z` não está definido"));
    let dir = std::env::temp_dir().join(format!("chimalab-cli-teste-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("script.chl");
    std::fs::write(&arq, "s = 0;\nfor k in 1:4:\n    s += k;\ns\n").unwrap();
    let o = Command::new(exe).arg(&arq).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&o.stdout), "s = 10\n");
    // Como documento: só a última instrução aparece.
    let doc = dir.join("doc.chl");
    std::fs::write(&doc, "a = 1\nb = a + 1\nb * 10\n").unwrap();
    let o = Command::new(exe)
        .args(["--documento".as_ref(), doc.as_os_str()])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&o.stdout), "ans = 20\n");
    let o = Command::new(exe)
        .args(["--documento".as_ref(), dir.join("nada.chl").as_os_str()])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    std::fs::remove_dir_all(&dir).unwrap();
    let o = Command::new(exe)
        .arg(dir.join("nao_existe.chl"))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("não foi possível ler"));
    let o = Command::new(exe).arg("--versao").output().unwrap();
    assert!(String::from_utf8_lossy(&o.stdout).starts_with("chimalab "));
    let o = Command::new(exe).args(["-x", "a", "b"]).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).starts_with("uso: chimalab"));
    for a in ["--ajuda", "--help", "-h"] {
        let o = Command::new(exe).arg(a).output().unwrap();
        assert!(o.status.success());
        let t = String::from_utf8_lossy(&o.stdout);
        assert!(t.starts_with("uso: chimalab") && t.contains("help()"), "{t}");
    }
    // Sem argumentos e sem terminal: lê o console da entrada padrão.
    let mut filho = Command::new(exe)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        filho
            .stdin
            .take()
            .unwrap()
            .write_all(b"a = 2;\na ^ 10\n")
            .unwrap();
    }
    let o = filho.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&o.stdout), "ans = 1024\n");
}

/// O erro mostra a linha do código e um `^` na coluna; tabulações ficam no recuo do `^`.
#[test]
fn erro_com_linha_e_marcador() {
    use chimalab_cli::formata_erro;
    use chimalab_runtime::ErroExec;
    let e = |linha, coluna| ErroExec {
        id: "x:y".into(),
        mensagem: "m".into(),
        linha,
        coluna,
    };
    assert_eq!(
        formata_erro("a = 1\nb = zz\n", &e(2, 5)),
        "erro: linha 2, coluna 5: m\n  b = zz\n      ^"
    );
    assert_eq!(
        formata_erro("\tx = y", &e(1, 6)),
        "erro: linha 1, coluna 6: m\n  \tx = y\n  \t    ^"
    );
    assert_eq!(
        formata_erro("é = ü", &e(1, 5)),
        "erro: linha 1, coluna 5: m\n  é = ü\n      ^"
    );
    // Linha fora do texto (fim da entrada): só a mensagem.
    assert_eq!(formata_erro("a", &e(3, 1)), "erro: linha 3, coluna 1: m");
}

/// 52.A: a reação ao Ctrl+C. No prompt, descarta o bloco; em execução, o primeiro pede a
/// interrupção e o segundo (antes de o primeiro ser atendido) encerra o processo.
#[test]
fn ctrl_c_reacoes() {
    let c = Controle::new();
    assert!(!c.executando());
    assert_eq!(c.ctrl_c(), Reacao::Descarta);
    assert_eq!(c.ctrl_c(), Reacao::Descarta);
    // Em execução (simulada por uma sessão que espera o sinal).
    let c2 = c.clone();
    let t = std::thread::spawn(move || {
        while !c2.executando() {
            std::thread::yield_now();
        }
        let a = c2.ctrl_c();
        let b = c2.ctrl_c();
        (a, b)
    });
    // `while` sem fim: só o pedido de interrupção o para. Entre os dois Ctrl+C o laço pode ter
    // atendido o primeiro, então o segundo é `Interrompe` ou `Encerra`. (A primeira entrada é o
    // laço: um Ctrl+C durante um comando curto que termina sem consultá-lo não vale para o
    // seguinte, que começa com o sinal desligado.)
    let mut saida = Vec::new();
    sessao(
        Cursor::new("while true:\n    pass\n\ny = 2\n"),
        &mut saida,
        false,
        &c,
    )
    .unwrap();
    let (a, b) = t.join().unwrap();
    assert_eq!(a, Reacao::Interrompe);
    assert!(matches!(b, Reacao::Interrompe | Reacao::Encerra), "{b:?}");
    let saida = String::from_utf8(saida).unwrap();
    assert!(saida.contains("execução interrompida"), "{saida}");
    // A sessão continua depois da interrupção.
    assert!(saida.ends_with("y = 2\n"), "{saida}");
    assert!(!c.executando());
}

/// Entrada que entrega uma linha por leitura e simula um Ctrl+C antes de uma linha dada.
struct ComCtrlC {
    linhas: Vec<&'static str>,
    k: usize,
    antes_de: usize,
    controle: Controle,
}

impl Read for ComCtrlC {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let Some(l) = self.linhas.get(self.k) else {
            return Ok(0);
        };
        if self.k == self.antes_de {
            assert_eq!(self.controle.ctrl_c(), Reacao::Descarta);
        }
        self.k += 1;
        buf[..l.len()].copy_from_slice(l.as_bytes());
        Ok(l.len())
    }
}

fn console_com_ctrl_c(linhas: Vec<&'static str>, antes_de: usize) -> String {
    let controle = Controle::new();
    let entrada = BufReader::new(ComCtrlC {
        linhas,
        k: 0,
        antes_de,
        controle: controle.clone(),
    });
    let mut saida = Vec::new();
    sessao(entrada, &mut saida, false, &controle).unwrap();
    String::from_utf8(saida).unwrap()
}

/// 52.A: Ctrl+C no prompt descarta o bloco que estava sendo digitado; a linha seguinte começa
/// uma entrada nova.
#[test]
fn ctrl_c_no_prompt_descarta_o_bloco() {
    let t = console_com_ctrl_c(vec!["if true:\n", "    a = 1\n", "b = 2\n", "a\n"], 2);
    assert_eq!(
        t,
        "b = 2\nerro: linha 1, coluna 1: `a` não está definido; você quis dizer `b`?\n  a\n  ^\n"
    );
    // Sem Ctrl+C, o mesmo bloco seria executado ao ser fechado.
    let t = console_com_ctrl_c(vec!["if true:\n", "    a = 1\n", "\n", "a\n"], 99);
    assert_eq!(t, "a = 1\na = 1\n");
    // Ctrl+C depois da última linha de um bloco sem linha em branco final: não executa.
    let t = console_com_ctrl_c(vec!["x = 1\n", "if true:\n", "    y = 1\n", ""], 3);
    assert_eq!(t, "x = 1\n");
    // Ctrl+C no prompt vazio não muda nada.
    let t = console_com_ctrl_c(vec!["x = 1\n", "x + 1\n"], 1);
    assert_eq!(t, "x = 1\nans = 2\n");
}

/// 52.A, no executável: SIGINT durante um laço sem fim para a execução com o erro de
/// interrupção e código de saída 1 (o processo não morre pelo sinal).
#[cfg(unix)]
#[test]
fn ctrl_c_no_executavel_interrompe_o_laco() {
    let exe = env!("CARGO_BIN_EXE_chimalab");
    let filho = Command::new(exe)
        .args(["-c", "disp(\"começou\")\nx = 0\nwhile true:\n    x += 1\n"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // O tratador é instalado antes da execução; dá tempo para ele e para o laço começar.
    std::thread::sleep(std::time::Duration::from_millis(500));
    let ok = Command::new("kill")
        .args(["-INT", &filho.id().to_string()])
        .status()
        .unwrap();
    assert!(ok.success());
    let o = filho.wait_with_output().unwrap();
    let erro = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "{erro}");
    assert!(erro.contains("execução interrompida"), "{erro}");
    assert!(erro.contains("x += 1") || erro.contains("while"), "{erro}");
}

/// 52.A, no executável: dois SIGINT durante uma conta longa dentro de uma embutida (o primeiro
/// ainda não foi atendido, porque o laço da embutida não consulta o sinal) encerram o processo
/// com o código 130 e a mensagem `interrompido`.
#[cfg(unix)]
#[test]
fn ctrl_c_duas_vezes_numa_embutida_encerra() {
    let exe = env!("CARGO_BIN_EXE_chimalab");
    // ~14 s num build de depuração; o teste termina em menos de 1 s.
    let filho = Command::new(exe)
        .args(["-c", "x = sort(rand(1, 1e7));\n"])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let sinal = || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        let ok = Command::new("kill")
            .args(["-INT", &filho.id().to_string()])
            .status()
            .unwrap();
        assert!(ok.success());
    };
    sinal();
    sinal();
    let o = filho.wait_with_output().unwrap();
    let erro = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(130), "{erro}");
    assert!(erro.contains("chimalab: interrompido"), "{erro}");
}
