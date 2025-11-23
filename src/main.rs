use std::fs::File;
use std::io::{self, Read};
use std::net::AddrParseError;
use std::net::IpAddr;
use std::num::ParseIntError;

// --- Definição dos Dados ---
#[derive(Debug)]
#[allow(dead_code)]
struct ServerConfig {
    host: IpAddr,
    port: u16,
    max_clients: u32,
    active: bool,
}

// --- Enum de Erros ---
// PROBLEMA 1: Este enum não implementa std::error::Error nem Display.
// Isso torna difícil interagir com outras bibliotecas ou imprimir o erro de forma amigável.
#[derive(Debug)]
#[allow(dead_code)] // Adicionado para evitar warnings enquanto o aluno não implementa o uso dos campos
enum ConfigError {
    Io(io::Error),
    ParseInt(ParseIntError),
    ParseAddr(AddrParseError),
    InvalidRule(String),
}

// PROBLEMA 2: Falta a implementação de `From<T>` para conversões automáticas.
// Sem isso, não podemos usar o operador `?` facilmente.

fn load_config(file_path: &str) -> Result<ServerConfig, ConfigError> {
    // PROBLEMA 3: Tratamento de erro extremamente verboso.
    // Estamos fazendo `match` manual para cada operação que pode falhar.

    // Tenta abrir o arquivo
    let file_result = File::open(file_path);
    let mut file = match file_result {
        Ok(f) => f,
        Err(e) => return Err(ConfigError::Io(e)), // Conversão manual do erro
    };

    let mut contents = String::new();
    // Tenta ler o arquivo
    if let Err(e) = file.read_to_string(&mut contents) {
        return Err(ConfigError::Io(e)); // Conversão manual repetitiva
    }

    // Valores padrão
    // Nota: O unwrap aqui é "seguro" pois é hardcoded, mas o resto não é.
    let mut host: IpAddr = "127.0.0.1".parse().unwrap();
    let mut port: u16 = 0;
    let mut max_clients: u32 = 0;
    let mut active: bool = false;

    for line in contents.lines() {
        // Parse manual simples da linha
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim();

            match key {
                "HOST" => {
                    // Tenta fazer o parse do IP
                    match value.parse() {
                        Ok(ip) => host = ip,
                        Err(e) => return Err(ConfigError::ParseAddr(e)),
                    }
                }
                "PORT" => {
                    // Tenta fazer o parse da Porta
                    match value.parse() {
                        Ok(p) => {
                            port = p;
                            // Validação de Regra de Negócio
                            if port < 1024 {
                                return Err(ConfigError::InvalidRule(
                                    format!("A porta {} é reservada (deve ser > 1024)", port)
                                ));
                            }
                        }
                        Err(e) => return Err(ConfigError::ParseInt(e)),
                    }
                }
                "MAX_CLIENTS" => {
                    // Tenta fazer o parse do Inteiro
                    match value.parse() {
                        Ok(n) => max_clients = n,
                        Err(e) => return Err(ConfigError::ParseInt(e)),
                    }
                }
                "ACTIVE" => {
                    active = value == "true";
                }
                _ => {} // Ignora chaves desconhecidas
            }
        }
    }

    // Validação Final
    if max_clients == 0 {
        return Err(ConfigError::InvalidRule("MAX_CLIENTS não pode ser zero".to_string()));
    }

    Ok(ServerConfig {
        host,
        port,
        max_clients,
        active,
    })
}

fn main() {
    let path = "server_config.conf";

    println!("--- Iniciando Leitura de Configuração ---");

    match load_config(path) {
        Ok(config) => println!("Sucesso! Configuração carregada:\n{:#?}", config),
        Err(e) => {
            // PROBLEMA 4: Como não implementamos Display, somos forçados a usar Debug {:?}
            // Além disso, não conseguimos ver a "Causa Raiz" (source) de forma padronizada.
            eprintln!("Erro (Debug): {:?}", e);
        }
    }
}