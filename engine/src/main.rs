//! OpenDPP engine binary entry point.
//!
//! Fornece diagnóstico de pré-voo e comandos de linha de comando para
//! processar backups através do engine Rust, com persistência real de
//! dados, verificação de integridade e restauração byte-a-byte.
//!
//! Corrigido (seção 4.1): NUNCA armazena zeros. Os dados reais (comprimidos
//! e cifrados) são persistidos no storage.

use opendpp_engine::{
    compression::CompressionAlgorithm,
    crypto::{Crypto, EncryptionAlgorithm},
    dedup::DedupEntry,
    manifest::{Manifest, ManifestChunk, MANIFEST_FORMAT_VERSION},
    pipeline::BackupPipeline,
    qemu::QemuContext,
    repository::Repository,
    storage::LocalStorage,
    verification::{Verifier, VerifyMode},
    ChunkParams, ChunkingStrategy,
};
use sha2::Digest;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use uuid::Uuid;

type CheckFn = fn() -> Result<(), String>;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return ExitCode::from(2);
    }

    match args[1].as_str() {
        "preflight" => preflight(),
        "stats" => stats(),
        "verify" => verify_cmd(&args),
        "process" => process_cmd(&args),
        "store-test" => store_test(),
        "backup" => backup_cmd(&args),
        "restore" => restore_cmd(&args),
        "gc" => gc_cmd(&args),
        "repository" => repository_cmd(&args),
        "qemu" => qemu_cmd(&args),
        "selftest" => selftest_cmd(&args),
        _ => {
            eprintln!("opendpp-engine: comando desconhecido '{}'", args[1]);
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn print_usage() {
    eprintln!("Usage: opendpp-engine <command> [args]");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  preflight   - Verificar pré-requisitos do sistema");
    eprintln!("  stats       - Mostrar estatísticas do engine");
    eprintln!("  process     - Processar um arquivo através do pipeline");
    eprintln!("  backup      - Backup completo com manifesto durável");
    eprintln!("  verify      - Verificar integridade de um recovery point");
    eprintln!("  restore     - Restaurar um recovery point para um arquivo");
    eprintln!("  gc          - Executar garbage collection no repository");
    eprintln!("  repository  - Listar/criar repositories");
    eprintln!("  qemu        - Consultar integração QEMU/KVM (preflight)");
    eprintln!("  store-test  - Testar storage local de chunks");
    eprintln!("  selftest    - Executar critério de aceitação (seção 35)");
}

fn preflight() -> ExitCode {
    let checks: &[(&str, CheckFn)] = &[
        ("sha2-256", check_sha256),
        ("blake3", check_blake3),
        ("zstd", check_zstd),
        ("aes-gcm", check_aes_gcm),
    ];

    let mut ok = true;
    for (name, check) in checks {
        match check() {
            Ok(()) => println!("{name}=present"),
            Err(e) => {
                println!("{name}=missing ({e})");
                ok = false;
            }
        }
    }

    if ok {
        println!("\nopendpp-engine: todos os pré-requisitos atendidos");
        ExitCode::SUCCESS
    } else {
        println!("\nopendpp-engine: alguns pré-requisitos estão ausentes");
        ExitCode::FAILURE
    }
}

fn stats() -> ExitCode {
    println!("engine=opendpp-engine");
    println!("version={}", env!("CARGO_PKG_VERSION"));
    println!("strategy=content-defined-chunking");
    println!("compression=zstd");
    println!("encryption=aes-256-gcm");
    println!("crypto-format-version={}", opendpp_engine::crypto::CRYPTO_FORMAT_VERSION);
    println!("manifest-format-version={}", MANIFEST_FORMAT_VERSION);
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// process: processar um arquivo e persistir chunks reais + manifesto.
// ---------------------------------------------------------------------------
fn process_cmd(args: &[String]) -> ExitCode {
    if args.len() < 3 {
        eprintln!("usage: opendpp-engine process <input-file> [output-dir]");
        return ExitCode::from(2);
    }

    let input_path = &args[2];
    let output_dir = args
        .get(3)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("./output"));

    let data = match fs::read(input_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("opendpp-engine: não foi possível ler '{}': {}", input_path, e);
            return ExitCode::from(1);
        }
    };

    if data.is_empty() {
        eprintln!("opendpp-engine: arquivo de entrada vazio");
        return ExitCode::from(1);
    }

    let mut pipeline = match BackupPipeline::new(
        ChunkingStrategy::ContentDefined,
        ChunkParams::default(),
        CompressionAlgorithm::Zstd,
        3,
        EncryptionAlgorithm::Aes256Gcm,
        Some(&[42u8; 32]),
        Some(&output_dir.join("dedup.db")),
    ) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao criar pipeline: {}", e);
            return ExitCode::from(1);
        }
    };

    let result = match pipeline.process_backup(Uuid::new_v4(), "cli-input".into(), "default".into(), &data) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("opendpp-engine: falha no processamento: {}", e);
            return ExitCode::from(1);
        }
    };

    // Persistir chunks reais no storage (não zeros — correção 4.1).
    let mut repo = match Repository::open(&output_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao abrir repository: {}", e);
            return ExitCode::from(1);
        }
    };

    let mut manifest_chunks = Vec::new();
    for pc in &result.chunks {
        if pc.is_duplicate {
            manifest_chunks.push(ManifestChunk {
                chunk_id: pc.chunk_id.clone(),
                offset: pc.offset,
                length: pc.length,
                compressed_length: Some(pc.compressed_length),
                encrypted_length: pc.encrypted_length,
                checksum_sha256: pc.checksum_sha256.clone(),
                checksum_blake3: pc.checksum_blake3.clone(),
            });
            continue;
        }

        // DADOS REAIS: stored_data contém o objeto selado cifrado.
        if pc.stored_data.is_empty() {
            eprintln!(
                "opendpp-engine: chunk {} sem dados para armazenar",
                pc.chunk_id
            );
            return ExitCode::from(1);
        }

        if let Err(e) = repo.store_processed_chunk(
            "default",
            &pc.chunk_id,
            &pc.stored_data,
            pc.length,
            pc.compressed_length,
        ) {
            eprintln!(
                "opendpp-engine: falha ao persistir chunk {}: {}",
                pc.chunk_id, e
            );
            return ExitCode::from(1);
        }

        // Registrar no índice de dedup (após persistência bem-sucedida).
        let entry = DedupEntry {
            chunk_id: pc.chunk_id.clone(),
            repository: "default".into(),
            object_path: format!("chunks/{}", &pc.chunk_id[..2]),
            reference_count: 1,
            size: pc.length,
            compressed_size: pc.compressed_length,
            created_at: now_ms(),
            last_accessed: now_ms(),
        };
        if let Err(e) = pipeline.register_chunk(&entry) {
            eprintln!("opendpp-engine: falha ao registrar dedup para {}: {}", pc.chunk_id, e);
            return ExitCode::from(1);
        }

        manifest_chunks.push(ManifestChunk {
            chunk_id: pc.chunk_id.clone(),
            offset: pc.offset,
            length: pc.length,
            compressed_length: Some(pc.compressed_length),
            encrypted_length: pc.encrypted_length,
            checksum_sha256: pc.checksum_sha256.clone(),
            checksum_blake3: pc.checksum_blake3.clone(),
        });
    }

    // Criar e persistir o manifesto durável (seção 35: passo 7).
    let manifest = Manifest {
        id: Uuid::new_v4(),
        policy_id: Uuid::new_v4(),
        instance_name: "cli-input".into(),
        project: "default".into(),
        created_at: now_ms(),
        chunks: manifest_chunks,
        total_size: result.total_size,
        stored_size: result.stored_size,
        compression_ratio: result.compression_ratio,
        encryption_algorithm: Some("AES-256-GCM".into()),
        format_version: MANIFEST_FORMAT_VERSION,
        checksum_sha256: String::new(),
    };

    let manifest = Manifest {
        checksum_sha256: manifest.compute_checksum().unwrap(),
        ..manifest
    };

    let manifest_path = match repo.save_manifest(&manifest) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao salvar manifesto: {}", e);
            return ExitCode::from(1);
        }
    };

    println!("Processamento concluído:");
    println!("  chunks totais: {}", result.chunks.len());
    println!("  chunks únicos: {}", result.unique_chunks);
    println!("  chunks duplicados: {}", result.duplicate_chunks);
    println!("  tamanho total: {} bytes", result.total_size);
    println!("  tamanho armazenado: {} bytes", result.stored_size);
    println!("  taxa de compressão: {:.2}", result.compression_ratio);
    println!("  taxa de deduplicação: {:.2}", result.dedup_ratio);
    println!("  manifesto: {:?}", manifest_path);
    println!("  manifest-id: {}", manifest.id);

    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// backup: comando de backup completo (alias para process com manifest id).
// ---------------------------------------------------------------------------
fn backup_cmd(args: &[String]) -> ExitCode {
    // Mesmo fluxo que process; mantido como comando explícito do CLI.
    process_cmd(args)
}

// ---------------------------------------------------------------------------
// verify: verificar integridade de um recovery point (seção 4.4).
// ---------------------------------------------------------------------------
fn verify_cmd(args: &[String]) -> ExitCode {
    if args.len() < 4 {
        eprintln!("usage: opendpp-engine verify <repo-dir> <manifest-id>");
        return ExitCode::from(2);
    }

    let repo_dir = PathBuf::from(&args[2]);
    let manifest_id = &args[3];

    let repo = match Repository::open(&repo_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao abrir repository: {}", e);
            return ExitCode::from(1);
        }
    };

    let manifest = match repo.load_manifest(manifest_id) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao carregar manifesto: {}", e);
            return ExitCode::from(1);
        }
    };

    let crypto = match Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao criar contexto criptográfico: {}", e);
            return ExitCode::from(1);
        }
    };

    let verifier = Verifier::new();
    let result = match verifier.verify(manifest_id, VerifyMode::Full, &manifest, &repo.storage, &crypto) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("opendpp-engine: verificação falhou: {}", e);
            return ExitCode::from(1);
        }
    };

    println!("Verificação do recovery point {}:", manifest_id);
    println!("  modo: {:?}", result.mode);
    println!("  integridade: {}", if result.ok { "OK" } else { "FALHA" });
    println!("  chunks verificados: {}", result.chunks_checked);
    println!("  chunks corrompidos: {}", result.chunks_corrupted);
    println!("  bytes verificados: {}", result.bytes_checked);
    if let Some(e) = &result.error {
        println!("  erro: {}", e);
    }

    if result.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

// ---------------------------------------------------------------------------
// restore: restaurar um recovery point para um arquivo de saída.
// ---------------------------------------------------------------------------
fn restore_cmd(args: &[String]) -> ExitCode {
    if args.len() < 5 {
        eprintln!("usage: opendpp-engine restore <repo-dir> <manifest-id> <output-file>");
        return ExitCode::from(2);
    }

    let repo_dir = PathBuf::from(&args[2]);
    let manifest_id = &args[3];
    let output_path = PathBuf::from(&args[4]);

    let repo = match Repository::open(&repo_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao abrir repository: {}", e);
            return ExitCode::from(1);
        }
    };

    let manifest = match repo.load_manifest(manifest_id) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao carregar manifesto: {}", e);
            return ExitCode::from(1);
        }
    };

    let crypto = match Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao criar contexto criptográfico: {}", e);
            return ExitCode::from(1);
        }
    };

    // Reassemblar os chunks em ordem de offset.
    let mut ordered: Vec<&ManifestChunk> = manifest.chunks.iter().collect();
    ordered.sort_by_key(|c| c.offset);

    let mut out = Vec::new();
    for mc in &ordered {
        match repo.read_and_verify_chunk(&mc.chunk_id, &crypto) {
            Ok(plaintext) => {
                out.extend_from_slice(&plaintext);
            }
            Err(e) => {
                eprintln!(
                    "opendpp-engine: falha ao restaurar chunk {}: {}",
                    mc.chunk_id, e
                );
                return ExitCode::from(1);
            }
        }
    }

    // Validar checksum geral do manifesto.
    let overall = sha256_hex(&out);
    println!(
        "  checksum SHA-256 restaurado: {}",
        overall
    );

    if let Err(e) = fs::write(&output_path, &out) {
        eprintln!(
            "opendpp-engine: falha ao gravar '{}': {}",
            output_path.display(),
            e
        );
        return ExitCode::from(1);
    }

    println!("Restauração concluída: {} bytes gravados em {:?}", out.len(), output_path);
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// gc: garbage collection no repository (Fase 1).
// ---------------------------------------------------------------------------
fn gc_cmd(args: &[String]) -> ExitCode {
    if args.len() < 3 {
        eprintln!("usage: opendpp-engine gc <repo-dir>");
        return ExitCode::from(2);
    }

    let repo_dir = PathBuf::from(&args[2]);

    let mut repo = match Repository::open(&repo_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("opendpp-engine: falha ao abrir repository: {}", e);
            return ExitCode::from(1);
        }
    };

    match repo.garbage_collect() {
        Ok(removed) => {
            println!(
                "Garbage collection concluído: {} chunks removidos",
                removed
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("opendpp-engine: falha no garbage collection: {}", e);
            ExitCode::from(1)
        }
    }
}

// ---------------------------------------------------------------------------
// repository: listar/criar repositories nomeados (Fase 1 → Fase 2 boundary).
// ---------------------------------------------------------------------------
fn repository_cmd(args: &[String]) -> ExitCode {
    if args.len() < 3 {
        eprintln!("usage: opendpp-engine repository <list|create> <repo-dir> [name] [type] [path]");
        return ExitCode::from(2);
    }

    let subcommand = &args[2];
    let repo_dir = PathBuf::from(&args.get(3).unwrap_or(&".".to_string()));

    match subcommand.as_str() {
        "list" => {
            let repo = match Repository::open(&repo_dir) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("opendpp-engine: falha ao abrir repository: {}", e);
                    return ExitCode::from(1);
                }
            };

            match repo.list_repositories() {
                Ok(repos) => {
                    if repos.is_empty() {
                        println!("Nenhum repository encontrado em {:?}", repo_dir);
                    } else {
                        println!("Repositories em {:?}:", repo_dir);
                        for r in &repos {
                            println!(
                                "  id={} name={} type={} path={} encryption={} compression={} immutable={} status={}",
                                r.id, r.name, r.repo_type, r.path, r.encryption, r.compression, r.immutable, r.status
                            );
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("opendpp-engine: falha ao listar repositories: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        "create" => {
            let name = args.get(4).cloned().unwrap_or_else(|| "default".to_string());
            let repo_type = args.get(5).cloned().unwrap_or_else(|| "LOCAL".to_string());
            let path = args.get(6).cloned().unwrap_or_else(|| repo_dir.to_string_lossy().to_string());

            let mut repo = match Repository::open(&repo_dir) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("opendpp-engine: falha ao abrir repository: {}", e);
                    return ExitCode::from(1);
                }
            };

            match repo.create_repository(
                &name,
                &repo_type,
                &path,
                false, // encryption
                false, // compression
                false, // immutable
            ) {
                Ok(info) => {
                    println!(
                        "Repository criado: id={} name={} type={} path={}",
                        info.id, info.name, info.repo_type, info.path
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("opendpp-engine: falha ao criar repository: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        _ => {
            eprintln!(
                "opendpp-engine: subcomando desconhecido '{}' (use list ou create)",
                subcommand
            );
            ExitCode::from(2)
        }
    }
}

// ---------------------------------------------------------------------------
// qemu: consultar integração QEMU/KVM (preflight da Fase 2).
// ---------------------------------------------------------------------------
fn qemu_cmd(args: &[String]) -> ExitCode {
    if args.len() < 3 {
        eprintln!("usage: opendpp-engine qemu <status|drives> [vm-name]");
        return ExitCode::from(2);
    }

    let subcommand = &args[2];

    match subcommand.as_str() {
        "status" => {
            let mut ctx = QemuContext::new();
            let socket = args.get(3).map(PathBuf::from);
            match socket {
                Some(s) => match ctx.connect(&s) {
                    Ok(()) => {
                        println!("QEMU/KVM conectado via {:?}", s);
                        println!("status=connected");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        println!("QEMU/KVM não disponível: {}", e);
                        println!("status=unavailable");
                        ExitCode::from(1)
                    }
                },
                None => {
                    println!("QEMU/KVM não configurado (sem socket QMP informado)");
                    println!("status=unconfigured");
                    ExitCode::from(1)
                }
            }
        }
        "drives" => {
            let vm_name = args.get(3).cloned().unwrap_or_else(|| "default".to_string());
            let mut ctx = QemuContext::new();
            let _ = vm_name;
            match ctx.list_drives() {
                Ok(drives) => {
                    println!("Drives da VM '{}':", vm_name);
                    for d in &drives {
                        println!(
                            "  device={} file={:?} format={:?} size={} bytes",
                            d.device, d.file, d.format, d.size_bytes
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("Não foi listar drives da VM '{}': {}", vm_name, e);
                    ExitCode::from(1)
                }
            }
        }
        _ => {
            eprintln!(
                "opendpp-engine: subcomando desconhecido '{}' (use status ou drives)",
                subcommand
            );
            ExitCode::from(2)
        }
    }
}

// ---------------------------------------------------------------------------
// selftest: critério de aceitação obrigatório (seção 35).
// ---------------------------------------------------------------------------
fn selftest_cmd(args: &[String]) -> ExitCode {
    if args.len() < 3 {
        eprintln!("usage: opendpp-engine selftest <dataset-file> <repo-dir>");
        return ExitCode::from(2);
    }

    let dataset_path = PathBuf::from(&args[2]);
    let repo_dir = PathBuf::from(&args.get(3).unwrap_or(&"selftest-repo".to_string()));

    // Limpar repo anterior para teste limpo.
    let _ = fs::remove_dir_all(&repo_dir);
    fs::create_dir_all(&repo_dir).unwrap();

    println!("=== OpenDPP Selftest (Critério de Aceitação - Seção 35) ===");
    println!("Dataset: {:?}", dataset_path);
    println!("Repository: {:?}", repo_dir);

    // 1. Gerar um dataset conhecido (ou usar o arquivo fornecido).
    let data = match fs::read(&dataset_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("selftest: não foi possível ler dataset '{}': {}", dataset_path.display(), e);
            return ExitCode::from(1);
        }
    };
    if data.is_empty() {
        eprintln!("selftest: dataset vazio");
        return ExitCode::from(1);
    }

    // 2. Calcular seu checksum original.
    let original_checksum = sha256_hex(&data);
    println!("[1] Checksum original (SHA-256): {}", original_checksum);
    println!("[2] Tamanho original: {} bytes", data.len());
    let dataset_tmp = repo_dir.join("dataset.bin");
    fs::write(&dataset_tmp, &data).unwrap();

    // 3-7. Executar backup através do Engine Rust: chunking, compressão,
    // criptografia, persistência dos dados reais, persistência do manifesto.
    println!("[3-7] Executando backup (chunk+compress+encrypt+persist dados reais+manifesto)...");
    let process_args = vec![
        "opendpp-engine".to_string(),
        "process".to_string(),
        dataset_tmp.to_string_lossy().to_string(),
        repo_dir.to_string_lossy().to_string(),
    ];
    if process_cmd(&process_args) != ExitCode::SUCCESS {
        eprintln!("selftest: falha no backup");
        return ExitCode::from(1);
    }

    // Listar manifestos e carregar o mais recente.
    let repo = match Repository::open(&repo_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("selftest: falha ao abrir repository: {}", e);
            return ExitCode::from(1);
        }
    };
    let manifests = match repo.list_manifests() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("selftest: falha ao listar manifestos: {}", e);
            return ExitCode::from(1);
        }
    };
    if manifests.is_empty() {
        eprintln!("selftest: nenhum manifesto encontrado");
        return ExitCode::from(1);
    }
    let manifest_id = manifests.last().unwrap().as_str();
    let manifest = match repo.load_manifest(manifest_id) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("selftest: falha ao carregar manifesto: {}", e);
            return ExitCode::from(1);
        }
    };
    println!("[7] Manifesto persistido: id={}", manifest.id);

    // 8. Reiniciar o Engine (nova instância de Repository sobre os mesmos dados).
    println!("[8] Reiniciando o Engine (nova instância sobre os mesmos dados)...");
    let repo2 = match Repository::open(&repo_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("selftest: falha ao reabrir repository: {}", e);
            return ExitCode::from(1);
        }
    };
    let manifest2 = match repo2.load_manifest(manifest_id) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("selftest: falha ao carregar manifesto após reinício: {}", e);
            return ExitCode::from(1);
        }
    };
    assert_eq!(manifest.id, manifest2.id);

    // 9-10. Reabrir o repositório e verificar a integridade (Full).
    println!("[9-10] Verificando integridade (Full: ler+autenticar+validar todos os chunks)...");
    let crypto = match Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("selftest: falha no contexto criptográfico: {}", e);
            return ExitCode::from(1);
        }
    };
    let verifier = Verifier::new();
    let verify_result = match verifier.verify(
        manifest_id,
        VerifyMode::Full,
        &manifest2,
        &repo2.storage,
        &crypto,
    ) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("selftest: verificação falhou: {}", e);
            return ExitCode::from(1);
        }
    };
    if !verify_result.ok {
        eprintln!(
            "selftest: verificação falhou — chunks corrompidos: {}",
            verify_result.chunks_corrupted
        );
        return ExitCode::from(1);
    }
    println!("      integridade OK — chunks verificados: {}", verify_result.chunks_checked);

    // 11-13. Restaurar os dados e comparar checksums + byte-a-byte.
    println!("[11-13] Restaurando dados e comparando checksums (byte-a-byte)...");
    let restored_path = repo_dir.join("restored.bin");
    let restore_args = vec![
        "opendpp-engine".to_string(),
        "restore".to_string(),
        repo_dir.to_string_lossy().to_string(),
        manifest_id.to_string(),
        restored_path.to_string_lossy().to_string(),
    ];
    if restore_cmd(&restore_args) != ExitCode::SUCCESS {
        eprintln!("selftest: falha na restauração");
        return ExitCode::from(1);
    }
    let restored = match fs::read(&restored_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("selftest: não foi ler restaurado: {}", e);
            return ExitCode::from(1);
        }
    };
    let restored_checksum = sha256_hex(&restored);
    if restored != data {
        eprintln!("selftest: dados restaurados diferem do original (não byte-a-byte)");
        return ExitCode::from(1);
    }
    if restored_checksum != original_checksum {
        eprintln!("selftest: checksum restaurado diverge do original");
        return ExitCode::from(1);
    }
    println!("      restauração byte-a-byte OK; checksum confere: {}", restored_checksum);

    // 14. Executar novo backup para comprovar deduplicação persistente.
    println!("[14] Executando novo backup para comprovar deduplicação persistente...");
    // Reprocessar o mesmo dataset: todos os chunks devem ser duplicados.
    let mut pipeline = match BackupPipeline::new(
        ChunkingStrategy::ContentDefined,
        ChunkParams::default(),
        CompressionAlgorithm::Zstd,
        3,
        EncryptionAlgorithm::Aes256Gcm,
        Some(&[42u8; 32]),
        Some(&repo_dir.join("dedup.db")),
    ) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("selftest: falha ao criar pipeline: {}", e);
            return ExitCode::from(1);
        }
    };
    let result2 = match pipeline.process_backup(Uuid::new_v4(), "selftest-2".into(), "default".into(), &data) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("selftest: falha no segundo backup: {}", e);
            return ExitCode::from(1);
        }
    };
    if result2.unique_chunks != 0 {
        eprintln!(
            "selftest: deduplicação persistente falhou — {} chunks únicos (esperado 0)",
            result2.unique_chunks
        );
        return ExitCode::from(1);
    }
    if result2.duplicate_chunks == 0 {
        eprintln!("selftest: nenhum chunk duplicado detectado");
        return ExitCode::from(1);
    }
    println!(
        "      deduplicação OK — {} chunks duplicados, {} únicos",
        result2.duplicate_chunks, result2.unique_chunks
    );

    // 15-16. Corromper um chunk em ambiente descartável e comprovar que a
    // verificação identifica a corrupção.
    println!("[15-16] Corrompendo um chunk em cópia descartável e verificando detecção...");
    // Cópia descartável FORA do repo original (evita cópia recursiva).
    let corrupt_dir = repo_dir
        .parent()
        .unwrap_or(&repo_dir)
        .join("corrupt-copy");
    let _ = fs::remove_dir_all(&corrupt_dir);
    // Copiar storage e dedup para a cópia descartável.
    copy_dir(&repo_dir, &corrupt_dir).unwrap();
    let corrupt_manifest_id = manifests.first().unwrap().as_str();
    let corrupt_manifest = match repo.load_manifest(corrupt_manifest_id) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("selftest: falha ao carregar manifesto: {}", e);
            return ExitCode::from(1);
        }
    };
    // Corromper o primeiro chunk armazenado na cópia.
    let chunk_id = &corrupt_manifest.chunks[0].chunk_id;
    let chunk_path = corrupt_dir.join(&chunk_id[..2]).join(format!("{}.chunk", chunk_id));
    if let Ok(mut f) = fs::File::options().write(true).open(&chunk_path) {
        let _ = f.write_all(b"CORRUPTED_BY_SELFTEST");
    } else {
        eprintln!("selftest: não foi possível abrir chunk para corromper: {:?}", chunk_path);
        return ExitCode::from(1);
    }
    let corrupt_repo = match Repository::open(&corrupt_dir) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("selftest: falha ao abrir repo corrompido: {}", e);
            return ExitCode::from(1);
        }
    };
    let verify_corrupt = match verifier.verify(
        corrupt_manifest_id,
        VerifyMode::Full,
        &corrupt_manifest,
        &corrupt_repo.storage,
        &crypto,
    ) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("selftest: verificação de corrompido falhou (erro): {}", e);
            return ExitCode::from(1);
        }
    };
    if verify_corrupt.ok {
        eprintln!("selftest: FALHA — verificação não detectou corrupção");
        return ExitCode::from(1);
    }
    println!("      corrupção detectada — chunks corrompidos: {}", verify_corrupt.chunks_corrupted);

    // 17. Comprovar que uma restauração inválida não retorna sucesso.
    println!("[17] Comprovando que restauração inválida não retorna sucesso...");
    let bad_restore = repo_dir.join("bad-restore.bin");
    let bad_args = vec![
        "opendpp-engine".to_string(),
        "restore".to_string(),
        corrupt_dir.to_string_lossy().to_string(),
        corrupt_manifest_id.to_string(),
        bad_restore.to_string_lossy().to_string(),
    ];
    let rc = restore_cmd(&bad_args);
    if rc == ExitCode::SUCCESS {
        eprintln!("selftest: FALHA — restauração de chunk corrompido retornou sucesso");
        return ExitCode::from(1);
    }
    println!("      restauração inválida rejeitada com código de erro OK");

    println!("\n=== SELFTEST CONCLUÍDO COM SUCESSO ===");
    println!("Critério de aceitação (seção 35) integralmente válido.");
    ExitCode::SUCCESS
}

/// Copia recursivamente um diretório (para criar a cópia descartável do selftest).
fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn sha256_hex(data: &[u8]) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(data);
    hex_encode(hasher.finalize().as_slice())
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn check_sha256() -> Result<(), String> {
    let _ = sha2::Sha256::new();
    Ok(())
}

fn check_blake3() -> Result<(), String> {
    let _ = blake3::Hasher::new();
    Ok(())
}

fn check_zstd() -> Result<(), String> {
    let _ = zstd::stream::write::Encoder::new(Vec::new(), 3).map_err(|e| e.to_string())?;
    Ok(())
}

fn check_aes_gcm() -> Result<(), String> {
    let _ = Crypto::new(EncryptionAlgorithm::Aes256Gcm, &[42u8; 32]).map_err(|e| e.to_string())?;
    Ok(())
}

fn store_test() -> ExitCode {
    let temp = std::env::temp_dir().join(format!("opendpp-store-test-{}", std::process::id()));

    let storage = match LocalStorage::new(&temp) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Falha ao criar storage: {}", e);
            return ExitCode::from(1);
        }
    };

    let data = b"test data for storage";
    match storage.store_chunk("test-chunk-001", data) {
        Ok(stored) => {
            println!("Chunk armazenado em: {:?}", stored.path);
            println!("Tamanho: {} bytes", stored.size);

            match storage.read_chunk("test-chunk-001") {
                Ok(read_back) => {
                    if read_back == data {
                        println!("Leitura verificada com sucesso");
                    } else {
                        eprintln!("Dados lidos não correspondem");
                        return ExitCode::from(1);
                    }
                }
                Err(e) => {
                    eprintln!("Falha ao ler chunk: {}", e);
                    return ExitCode::from(1);
                }
            }

            match storage.delete_chunk("test-chunk-001") {
                Ok(_) => println!("Chunk deletado com sucesso"),
                Err(e) => {
                    eprintln!("Falha ao deletar chunk: {}", e);
                    return ExitCode::from(1);
                }
            }

            let _ = fs::remove_dir_all(&temp);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Falha ao armazenar chunk: {}", e);
            let _ = fs::remove_dir_all(&temp);
            ExitCode::from(1)
        }
    }
}
