use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const CHUNK_SIZE_BYTES: usize = 64 * 1024;
pub const LIAURA_FILE_PROTOCOL: &str = "/liaura/file/1.0.0";
pub const MAX_CONCURRENT_TRANSFERS: usize = 3;

#[derive(Debug, Default)]
pub struct TransferScheduler {
    active_ids: Vec<String>,
    queued_ids: Vec<String>,
}

impl TransferScheduler {
    pub fn enqueue(&mut self, transfer_id: &str) -> bool {
        if self.active_ids.len() < MAX_CONCURRENT_TRANSFERS {
            self.active_ids.push(transfer_id.to_string());
            true
        } else {
            self.queued_ids.push(transfer_id.to_string());
            false
        }
    }

    pub fn complete(&mut self, transfer_id: &str) -> Option<String> {
        self.active_ids.retain(|id| id != transfer_id);
        if self.active_ids.len() < MAX_CONCURRENT_TRANSFERS && !self.queued_ids.is_empty() {
            let next = self.queued_ids.remove(0);
            self.active_ids.push(next.clone());
            return Some(next);
        }
        None
    }

    pub fn active_count(&self) -> usize {
        self.active_ids.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileOffer {
    pub transfer_id: String,
    pub sender_peer_id: String,
    pub file_name: String,
    pub file_size_bytes: u64,
    pub mime_type: String,
    pub sha256_expected: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileDecision {
    pub transfer_id: String,
    pub accepted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChunk {
    pub transfer_id: String,
    pub chunk_index: u64,
    pub total_chunks: u64,
    pub data: Vec<u8>,
}

/// Sanitiza o nome do arquivo contra path traversal (`..`, `/`, `\`, caracteres de controle).
pub fn sanitize_filename(raw: &str) -> Result<String, String> {
    let base = raw.replace(['/', '\\', '\0'], "_").replace("..", "_");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();

    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return Err("Nome de arquivo inválido.".to_string());
    }
    Ok(cleaned)
}

/// Resolve um caminho seguro sem sobrescrever arquivos existentes (`arquivo (1).ext`).
pub fn resolve_non_colliding_path(dir: &Path, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("arquivo");
    let ext = path.extension().and_then(|e| e.to_str());

    let mut idx = 1u32;
    loop {
        let next_name = match ext {
            Some(e) if !e.is_empty() => format!("{stem} ({idx}).{e}"),
            _ => format!("{stem} ({idx})"),
        };
        let next_path = dir.join(next_name);
        if !next_path.exists() {
            return next_path;
        }
        idx += 1;
    }
}

pub fn compute_file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Falha ao abrir arquivo: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Falha ao ler arquivo: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Anexa um chunk ao arquivo temporário `.part` e retorna o total de bytes gravados.
pub fn append_chunk_to_part(part_path: &Path, chunk: &[u8]) -> Result<u64, String> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(part_path)
        .map_err(|e| format!("Falha ao abrir .part: {e}"))?;
    file.write_all(chunk)
        .map_err(|e| format!("Falha ao gravar chunk: {e}"))?;
    let meta = file
        .metadata()
        .map_err(|e| format!("Falha ao ler metadados .part: {e}"))?;
    Ok(meta.len())
}

/// Verifica SHA-256 do `.part` antes de renomear para o destino final; descarta se corrompido.
pub fn finalize_part_with_sha256(
    part_path: &Path,
    final_path: &Path,
    expected_sha256: &str,
) -> Result<(), String> {
    let actual = compute_file_sha256(part_path)?;
    if !actual.eq_ignore_ascii_case(expected_sha256.trim()) {
        let _ = std::fs::remove_file(part_path);
        return Err("Integridade SHA-256 falhou: arquivo descartado.".to_string());
    }
    std::fs::rename(part_path, final_path)
        .map_err(|e| format!("Falha ao finalizar arquivo: {e}"))?;
    Ok(())
}

/// Remove arquivo `.part` incompleto em caso de cancelamento definitivo.
pub fn cancel_and_cleanup_part(part_path: &Path) -> Result<(), String> {
    if part_path.exists() {
        std::fs::remove_file(part_path).map_err(|e| format!("Falha ao limpar .part: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_path_traversal_attempts() {
        let safe = sanitize_filename("../../etc/passwd").unwrap();
        assert!(!safe.contains(".."));
        assert!(!safe.contains('/'));
        assert!(sanitize_filename("   ").is_err());
    }

    #[test]
    fn avoids_overwriting_existing_files() {
        let dir = std::env::temp_dir().join(format!("liaura_ft_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let first = dir.join("doc.pdf");
        std::fs::write(&first, b"v1").unwrap();

        let second = resolve_non_colliding_path(&dir, "doc.pdf");
        assert_eq!(second.file_name().unwrap().to_str().unwrap(), "doc (1).pdf");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn computes_sha256_correctly() {
        let dir = std::env::temp_dir().join(format!("liaura_sha_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let f = dir.join("hello.txt");
        std::fs::write(&f, b"liaura").unwrap();
        let hash = compute_file_sha256(&f).unwrap();
        assert_eq!(hash.len(), 64);

        let part = dir.join("recv.bin.part");
        let final_ok = dir.join("recv.bin");
        append_chunk_to_part(&part, b"lia").unwrap();
        let offset = append_chunk_to_part(&part, b"ura").unwrap();
        assert_eq!(offset, 6);
        finalize_part_with_sha256(&part, &final_ok, &hash).expect("SHA-256 deve conferir");
        assert!(final_ok.exists());

        let bad_part = dir.join("bad.bin.part");
        append_chunk_to_part(&bad_part, b"adulterado").unwrap();
        assert!(finalize_part_with_sha256(&bad_part, &dir.join("bad.bin"), &hash).is_err());
        assert!(!bad_part.exists());

        let mut sched = TransferScheduler::default();
        assert!(sched.enqueue("t1"));
        assert!(sched.enqueue("t2"));
        assert!(sched.enqueue("t3"));
        assert!(!sched.enqueue("t4"));
        assert_eq!(sched.active_count(), 3);
        assert_eq!(sched.complete("t1").as_deref(), Some("t4"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
