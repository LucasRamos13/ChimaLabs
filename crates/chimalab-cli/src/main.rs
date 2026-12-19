//! Executável `chimalab`: console interativo, `chimalab arquivo` ou `chimalab -c "código"`.

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use chimalab_cli::{Controle, Reacao, executa_documento, executa_programa, sessao};

const USO: &str = "uso: chimalab [arquivo | --documento arquivo | -c código | --versao | --ajuda]

  chimalab               console interativo (linha em branco fecha um bloco; Ctrl+C
                         interrompe a execução ou descarta o bloco; Ctrl+D sai)
  chimalab arquivo.chl   executa o arquivo
  chimalab -c \"código\"   executa o código dado
  --documento arquivo    executa como documento: só a última expressão aparece
  --versao               mostra a versão
  --ajuda                mostra esta ajuda

Dentro do console, help() lista as funções embutidas.";

/// Liga o Ctrl+C ao controle. Se não der (o sistema recusou), o Ctrl+C mantém o efeito padrão
/// de encerrar o processo.
fn instala_ctrl_c(controle: &Controle, interativo: bool) {
    let c = controle.clone();
    let r = ctrlc::set_handler(move || match c.ctrl_c() {
        Reacao::Interrompe => {}
        Reacao::Encerra => {
            eprintln!("\nchimalab: interrompido");
            std::process::exit(130);
        }
        Reacao::Descarta => {
            if interativo {
                print!("\n>> ");
                let _ = io::stdout().flush();
            }
        }
    });
    if let Err(e) = r {
        eprintln!("chimalab: Ctrl+C não pôde ser tratado ({e}); ele encerrará o processo");
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let controle = Controle::new();
    let mut documento = false;
    let src = match args.as_slice() {
        [] => {
            let stdin = io::stdin();
            let interativo = stdin.is_terminal();
            instala_ctrl_c(&controle, interativo);
            if interativo {
                println!(
                    "ChimaLab {} — linha em branco fecha um bloco; Ctrl+C interrompe; Ctrl+D sai.",
                    env!("CARGO_PKG_VERSION")
                );
            }
            return match sessao(stdin.lock(), &mut io::stdout(), interativo, &controle) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("chimalab: {e}");
                    ExitCode::FAILURE
                }
            };
        }
        [a] if a == "--ajuda" || a == "--help" || a == "-h" => {
            println!("{USO}");
            return ExitCode::SUCCESS;
        }
        [v] if v == "--versao" || v == "--version" => {
            println!("chimalab {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        [c, codigo] if c == "-c" => codigo.clone(),
        [d, arquivo] if d == "--documento" => {
            documento = true;
            match std::fs::read_to_string(arquivo) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("chimalab: não foi possível ler {arquivo}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        [arquivo] if !arquivo.starts_with('-') => match std::fs::read_to_string(arquivo) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("chimalab: não foi possível ler {arquivo}: {e}");
                return ExitCode::FAILURE;
            }
        },
        _ => {
            eprintln!("{}", USO.lines().next().unwrap_or(USO));
            return ExitCode::from(2);
        }
    };
    instala_ctrl_c(&controle, false);
    let (texto, erro) = if documento {
        executa_documento(&src, &controle)
    } else {
        executa_programa(&src, &controle)
    };
    if !texto.is_empty() {
        println!("{texto}");
    }
    let _ = io::stdout().flush();
    match erro {
        Some(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
        None => ExitCode::SUCCESS,
    }
}
